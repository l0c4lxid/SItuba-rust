use jni::objects::{JClass, JObject, JString, JValue};
use jni::JavaVM;
use std::path::PathBuf;
use std::sync::OnceLock;

const PREFS_NAME: &str = "situba_auth";
const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const FLAG_GRANT_READ_URI_PERMISSION: i32 = 0x0000_0001;
const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

static JAVA_VM: OnceLock<JavaVM> = OnceLock::new();

struct BridgeErr(String);

impl From<jni::errors::Error> for BridgeErr {
    fn from(err: jni::errors::Error) -> Self {
        Self(format!("JNI error: {err}"))
    }
}

fn with_android_env<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut jni::JNIEnv<'_>, &JObject<'_>) -> Result<T, String>,
{
    let android_ctx = ndk_context::android_context();
    let vm_ptr = android_ctx.vm();
    let ctx_ptr = android_ctx.context();
    if vm_ptr.is_null() || ctx_ptr.is_null() {
        return Err("Konteks Android belum tersedia.".to_string());
    }

    let vm = if let Some(cached) = JAVA_VM.get() {
        cached
    } else {
        let raw_vm = unsafe { JavaVM::from_raw(vm_ptr as _) }
            .map_err(|e| format!("Gagal mengakses JavaVM Android: {e}"))?;
        let _ = JAVA_VM.set(raw_vm);
        JAVA_VM
            .get()
            .ok_or_else(|| "Gagal menginisialisasi JavaVM Android.".to_string())?
    };

    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Gagal menghubungkan thread JNI: {e}"))?;
    let ctx_obj = unsafe { JObject::from_raw(ctx_ptr as _) };

    let res = env
        .with_local_frame(48, |inner_env| {
            f(inner_env, &ctx_obj).map_err(BridgeErr)
        })
        .map_err(|e| e.0);

    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    res
}

fn jni_err(env: &mut jni::JNIEnv<'_>, ctx: &str, err: jni::errors::Error) -> String {
    let mut detail: Option<String> = None;
    if env.exception_check().unwrap_or(false) {
        let throwable = env.exception_occurred().ok();
        let _ = env.exception_clear();
        if let Some(t) = throwable {
            if !t.is_null() {
                if let Ok(msg_val) =
                    env.call_method(&t, "toString", "()Ljava/lang/String;", &[])
                {
                    if let Ok(msg_obj) = msg_val.l() {
                        if !msg_obj.is_null() {
                            let jstr = JString::from(msg_obj);
                            detail = env.get_string(&jstr).ok().map(String::from);
                        }
                    }
                }
                if env.exception_check().unwrap_or(false) {
                    let _ = env.exception_clear();
                }
            }
        }
    }
    match detail {
        Some(d) if !d.trim().is_empty() => format!("{ctx}: {err} ({d})"),
        _ => format!("{ctx}: {err}"),
    }
}

/// Reads a persisted string from private Android `SharedPreferences`.
pub fn prefs_get(key: &str) -> Option<String> {
    with_android_env(|env, ctx_obj| {
        let jname = env
            .new_string(PREFS_NAME)
            .map_err(|e| jni_err(env, "new_string prefs", e))?;
        let jname_obj: JObject<'_> = jname.into();
        let prefs = env
            .call_method(
                ctx_obj,
                "getSharedPreferences",
                "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                &[JValue::Object(&jname_obj), JValue::Int(0)],
            )
            .map_err(|e| jni_err(env, "getSharedPreferences", e))?
            .l()
            .map_err(|e| jni_err(env, "SharedPreferences object", e))?;
        if prefs.is_null() {
            return Err("SharedPreferences mengembalikan null.".to_string());
        }

        let jkey = env
            .new_string(key)
            .map_err(|e| jni_err(env, "new_string key", e))?;
        let jkey_obj: JObject<'_> = jkey.into();
        let null_default = JObject::null();
        let val_obj = env
            .call_method(
                &prefs,
                "getString",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&jkey_obj), JValue::Object(&null_default)],
            )
            .map_err(|e| jni_err(env, "SharedPreferences.getString", e))?
            .l()
            .map_err(|e| jni_err(env, "getString result", e))?;
        if val_obj.is_null() {
            return Err("Nilai belum tersimpan.".to_string());
        }

        let jstr = JString::from(val_obj);
        let value: String = env
            .get_string(&jstr)
            .map_err(|e| jni_err(env, "get_string prefs", e))?
            .into();
        Ok(value)
    })
    .ok()
}

/// Synchronously writes and commits a string into private Android `SharedPreferences`.
pub fn prefs_set(key: &str, value: &str) -> bool {
    with_android_env(|env, ctx_obj| {
        let jname = env
            .new_string(PREFS_NAME)
            .map_err(|e| jni_err(env, "new_string prefs", e))?;
        let jname_obj: JObject<'_> = jname.into();
        let prefs = env
            .call_method(
                ctx_obj,
                "getSharedPreferences",
                "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                &[JValue::Object(&jname_obj), JValue::Int(0)],
            )
            .map_err(|e| jni_err(env, "getSharedPreferences", e))?
            .l()
            .map_err(|e| jni_err(env, "SharedPreferences object", e))?;

        let editor = env
            .call_method(
                &prefs,
                "edit",
                "()Landroid/content/SharedPreferences$Editor;",
                &[],
            )
            .map_err(|e| jni_err(env, "SharedPreferences.edit", e))?
            .l()
            .map_err(|e| jni_err(env, "Editor object", e))?;

        let jkey = env
            .new_string(key)
            .map_err(|e| jni_err(env, "new_string key", e))?;
        let jval = env
            .new_string(value)
            .map_err(|e| jni_err(env, "new_string value", e))?;
        let jkey_obj: JObject<'_> = jkey.into();
        let jval_obj: JObject<'_> = jval.into();

        let _ = env
            .call_method(
                &editor,
                "putString",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                &[JValue::Object(&jkey_obj), JValue::Object(&jval_obj)],
            )
            .map_err(|e| jni_err(env, "Editor.putString", e))?;

        let ok = env
            .call_method(&editor, "commit", "()Z", &[])
            .map_err(|e| jni_err(env, "Editor.commit", e))?
            .z()
            .map_err(|e| jni_err(env, "commit bool", e))?;
        Ok(ok)
    })
    .unwrap_or(false)
}

/// Synchronously removes a key from private Android `SharedPreferences`.
pub fn prefs_remove(key: &str) {
    let _ = with_android_env(|env, ctx_obj| {
        let jname = env
            .new_string(PREFS_NAME)
            .map_err(|e| jni_err(env, "new_string prefs", e))?;
        let jname_obj: JObject<'_> = jname.into();
        let prefs = env
            .call_method(
                ctx_obj,
                "getSharedPreferences",
                "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                &[JValue::Object(&jname_obj), JValue::Int(0)],
            )
            .map_err(|e| jni_err(env, "getSharedPreferences", e))?
            .l()
            .map_err(|e| jni_err(env, "SharedPreferences object", e))?;

        let editor = env
            .call_method(
                &prefs,
                "edit",
                "()Landroid/content/SharedPreferences$Editor;",
                &[],
            )
            .map_err(|e| jni_err(env, "SharedPreferences.edit", e))?
            .l()
            .map_err(|e| jni_err(env, "Editor object", e))?;

        let jkey = env
            .new_string(key)
            .map_err(|e| jni_err(env, "new_string key", e))?;
        let jkey_obj: JObject<'_> = jkey.into();
        let _ = env
            .call_method(
                &editor,
                "remove",
                "(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                &[JValue::Object(&jkey_obj)],
            )
            .map_err(|e| jni_err(env, "Editor.remove", e))?;

        let _ = env
            .call_method(&editor, "commit", "()Z", &[])
            .map_err(|e| jni_err(env, "Editor.commit", e))?;
        Ok(())
    });
}

/// Returns the app-private internal cache directory (`Context.getCacheDir()`).
pub fn cache_dir() -> Option<PathBuf> {
    with_android_env(|env, ctx_obj| {
        let file_obj = env
            .call_method(ctx_obj, "getCacheDir", "()Ljava/io/File;", &[])
            .map_err(|e| jni_err(env, "getCacheDir", e))?
            .l()
            .map_err(|e| jni_err(env, "getCacheDir object", e))?;
        if file_obj.is_null() {
            return Err("getCacheDir mengembalikan null.".to_string());
        }
        let path_obj = env
            .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .map_err(|e| jni_err(env, "getAbsolutePath", e))?
            .l()
            .map_err(|e| jni_err(env, "getAbsolutePath string", e))?;
        let jstr = JString::from(path_obj);
        let path: String = env
            .get_string(&jstr)
            .map_err(|e| jni_err(env, "get_string", e))?
            .into();
        if path.trim().is_empty() {
            Err("Path cache direktori aplikasi kosong.".to_string())
        } else {
            Ok(PathBuf::from(path))
        }
    })
    .ok()
}

/// Returns the app-private internal files directory (`Context.getFilesDir()`).
pub fn files_dir() -> Option<PathBuf> {
    with_android_env(|env, ctx_obj| {
        let file_obj = env
            .call_method(ctx_obj, "getFilesDir", "()Ljava/io/File;", &[])
            .map_err(|e| jni_err(env, "getFilesDir", e))?
            .l()
            .map_err(|e| jni_err(env, "getFilesDir object", e))?;
        if file_obj.is_null() {
            return Err("getFilesDir mengembalikan null.".to_string());
        }
        let path_obj = env
            .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .map_err(|e| jni_err(env, "getAbsolutePath", e))?
            .l()
            .map_err(|e| jni_err(env, "getAbsolutePath string", e))?;
        let jstr = JString::from(path_obj);
        let path: String = env
            .get_string(&jstr)
            .map_err(|e| jni_err(env, "get_string", e))?
            .into();
        if path.trim().is_empty() {
            Err("Path direktori aplikasi kosong.".to_string())
        } else {
            Ok(PathBuf::from(path))
        }
    })
    .ok()
}

/// Returns the app-specific external Downloads directory (`Context.getExternalFilesDir("Download")`).
pub fn external_downloads_dir() -> Option<PathBuf> {
    with_android_env(|env, ctx_obj| {
        let jtype = env
            .new_string("Download")
            .map_err(|e| jni_err(env, "new_string Download", e))?;
        let jtype_obj: JObject<'_> = jtype.into();
        let file_obj = env
            .call_method(
                ctx_obj,
                "getExternalFilesDir",
                "(Ljava/lang/String;)Ljava/io/File;",
                &[JValue::Object(&jtype_obj)],
            )
            .map_err(|e| jni_err(env, "getExternalFilesDir", e))?
            .l()
            .map_err(|e| jni_err(env, "getExternalFilesDir object", e))?;
        if file_obj.is_null() {
            return Err("getExternalFilesDir mengembalikan null.".to_string());
        }
        let path_obj = env
            .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .map_err(|e| jni_err(env, "getAbsolutePath", e))?
            .l()
            .map_err(|e| jni_err(env, "getAbsolutePath string", e))?;
        let jstr = JString::from(path_obj);
        let path: String = env
            .get_string(&jstr)
            .map_err(|e| jni_err(env, "get_string", e))?
            .into();
        if path.trim().is_empty() {
            Err("Path folder unduhan eksternal kosong.".to_string())
        } else {
            Ok(PathBuf::from(path))
        }
    })
    .ok()
}

/// Opens an HTTP(S) URL in the default Android browser via `webbrowser` with direct JNI fallback.
pub fn open_external_url(url: &str) -> Result<(), String> {
    if webbrowser::open(url).is_ok() {
        return Ok(());
    }

    with_android_env(|env, ctx_obj| {
        let jurl = env
            .new_string(url)
            .map_err(|e| jni_err(env, "new_string url", e))?;
        let jurl_obj: JObject<'_> = jurl.into();
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&jurl_obj)],
            )
            .map_err(|e| jni_err(env, "Uri.parse", e))?
            .l()
            .map_err(|e| jni_err(env, "Uri object", e))?;

        let action_view = env
            .get_static_field("android/content/Intent", "ACTION_VIEW", "Ljava/lang/String;")
            .map_err(|e| jni_err(env, "Intent.ACTION_VIEW", e))?
            .l()
            .map_err(|e| jni_err(env, "ACTION_VIEW object", e))?;

        let intent = env
            .new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[JValue::Object(&action_view), JValue::Object(&uri)],
            )
            .map_err(|e| jni_err(env, "new Intent VIEW", e))?;

        let _ = env
            .call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)],
            )
            .map_err(|e| jni_err(env, "Intent.addFlags", e))?;

        env.call_method(
            ctx_obj,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )
        .map_err(|e| jni_err(env, "startActivity VIEW", e))?;
        Ok(())
    })
}

/// Saves an exported `.xlsx` workbook to Android Downloads (`Download/SITUBA` on API 29+)
/// using `IS_PENDING` atomic write and opens the Android Share Sheet chooser.
pub fn save_and_share_xlsx(filename: &str, bytes: &[u8]) -> Result<String, String> {
    match save_and_share_mediastore(filename, bytes) {
        Ok(display_path) => Ok(display_path),
        Err(media_err) => {
            let dir = external_downloads_dir()
                .or_else(files_dir)
                .ok_or_else(|| format!("Gagal ekspor Excel ({media_err}). Folder aplikasi tidak tersedia."))?;
            std::fs::create_dir_all(&dir)
                .map_err(|e| format!("Gagal membuat folder ekspor: {e}"))?;
            let path = dir.join(filename);
            std::fs::write(&path, bytes)
                .map_err(|e| format!("Gagal menyimpan berkas ekspor: {e}"))?;
            Ok(path.display().to_string())
        }
    }
}

fn save_and_share_mediastore(filename: &str, bytes: &[u8]) -> Result<String, String> {
    with_android_env(|env, ctx_obj| {
        let sdk_int = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
            .map_err(|e| jni_err(env, "Build.VERSION.SDK_INT", e))?
            .i()
            .map_err(|e| jni_err(env, "SDK_INT int", e))?;
        if sdk_int < 29 {
            return Err("MediaStore.Downloads memerlukan Android 10 (API 29) ke atas.".to_string());
        }

        let values = env
            .new_object("android/content/ContentValues", "()V", &[])
            .map_err(|e| jni_err(env, "new ContentValues", e))?;

        put_cv_str(env, &values, "_display_name", filename)?;
        put_cv_str(env, &values, "mime_type", XLSX_MIME)?;
        put_cv_str(env, &values, "relative_path", "Download/SITUBA")?;
        put_cv_int(env, &values, "is_pending", 1)?;

        let collection_uri = env
            .get_static_field(
                "android/provider/MediaStore$Downloads",
                "EXTERNAL_CONTENT_URI",
                "Landroid/net/Uri;",
            )
            .map_err(|e| jni_err(env, "MediaStore.Downloads.EXTERNAL_CONTENT_URI", e))?
            .l()
            .map_err(|e| jni_err(env, "Downloads URI object", e))?;

        let resolver = env
            .call_method(
                ctx_obj,
                "getContentResolver",
                "()Landroid/content/ContentResolver;",
                &[],
            )
            .map_err(|e| jni_err(env, "getContentResolver", e))?
            .l()
            .map_err(|e| jni_err(env, "ContentResolver object", e))?;

        let item_uri = env
            .call_method(
                &resolver,
                "insert",
                "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
                &[JValue::Object(&collection_uri), JValue::Object(&values)],
            )
            .map_err(|e| jni_err(env, "ContentResolver.insert", e))?
            .l()
            .map_err(|e| jni_err(env, "inserted Uri", e))?;
        if item_uri.is_null() {
            return Err("MediaStore.insert mengembalikan null.".to_string());
        }

        let stream_res = env.call_method(
            &resolver,
            "openOutputStream",
            "(Landroid/net/Uri;)Ljava/io/OutputStream;",
            &[JValue::Object(&item_uri)],
        );
        let stream = match stream_res.and_then(|v| v.l()) {
            Ok(s) if !s.is_null() => s,
            Ok(_) => {
                delete_mediastore_item(env, &resolver, &item_uri);
                return Err("openOutputStream mengembalikan null.".to_string());
            }
            Err(e) => {
                let msg = jni_err(env, "openOutputStream", e);
                delete_mediastore_item(env, &resolver, &item_uri);
                return Err(msg);
            }
        };

        let write_result = write_stream_bytes(env, &stream, bytes);
        let _ = env.call_method(&stream, "flush", "()V", &[]);
        let _ = env.call_method(&stream, "close", "()V", &[]);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        if let Err(err) = write_result {
            delete_mediastore_item(env, &resolver, &item_uri);
            return Err(err);
        }

        let cv_done = env
            .new_object("android/content/ContentValues", "()V", &[])
            .map_err(|e| jni_err(env, "new ContentValues done", e))?;
        put_cv_int(env, &cv_done, "is_pending", 0)?;
        let null_str = JObject::null();
        let null_arr = JObject::null();
        let _ = env
            .call_method(
                &resolver,
                "update",
                "(Landroid/net/Uri;Landroid/content/ContentValues;Ljava/lang/String;[Ljava/lang/String;)I",
                &[
                    JValue::Object(&item_uri),
                    JValue::Object(&cv_done),
                    JValue::Object(&null_str),
                    JValue::Object(&null_arr),
                ],
            )
            .map_err(|e| jni_err(env, "ContentResolver.update is_pending", e))?;

        let _ = launch_share_chooser(env, ctx_obj, &item_uri, filename);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }

        Ok(format!("Download/SITUBA/{filename}"))
    })
}

fn delete_mediastore_item(env: &mut jni::JNIEnv<'_>, resolver: &JObject<'_>, uri: &JObject<'_>) {
    let null_obj = JObject::null();
    let _ = env.call_method(
        resolver,
        "delete",
        "(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I",
        &[
            JValue::Object(uri),
            JValue::Object(&null_obj),
            JValue::Object(&null_obj),
        ],
    );
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

fn put_cv_str(
    env: &mut jni::JNIEnv<'_>,
    values: &JObject<'_>,
    key: &str,
    val: &str,
) -> Result<(), String> {
    let jkey = env
        .new_string(key)
        .map_err(|e| jni_err(env, "new_string key", e))?;
    let jval = env
        .new_string(val)
        .map_err(|e| jni_err(env, "new_string val", e))?;
    let kobj: JObject<'_> = jkey.into();
    let vobj: JObject<'_> = jval.into();
    env.call_method(
        values,
        "put",
        "(Ljava/lang/String;Ljava/lang/String;)V",
        &[JValue::Object(&kobj), JValue::Object(&vobj)],
    )
    .map_err(|e| jni_err(env, "ContentValues.put str", e))?;
    Ok(())
}

fn put_cv_int(
    env: &mut jni::JNIEnv<'_>,
    values: &JObject<'_>,
    key: &str,
    val: i32,
) -> Result<(), String> {
    let jkey = env
        .new_string(key)
        .map_err(|e| jni_err(env, "new_string key", e))?;
    let kobj: JObject<'_> = jkey.into();
    let jint_obj = env
        .call_static_method(
            "java/lang/Integer",
            "valueOf",
            "(I)Ljava/lang/Integer;",
            &[JValue::Int(val)],
        )
        .map_err(|e| jni_err(env, "Integer.valueOf", e))?
        .l()
        .map_err(|e| jni_err(env, "Integer object", e))?;
    env.call_method(
        values,
        "put",
        "(Ljava/lang/String;Ljava/lang/Integer;)V",
        &[JValue::Object(&kobj), JValue::Object(&jint_obj)],
    )
    .map_err(|e| jni_err(env, "ContentValues.put int", e))?;
    Ok(())
}

fn write_stream_bytes(
    env: &mut jni::JNIEnv<'_>,
    stream: &JObject<'_>,
    bytes: &[u8],
) -> Result<(), String> {
    for chunk in bytes.chunks(65_536) {
        let len = i32::try_from(chunk.len())
            .map_err(|_| "Ukuran chunk berkas terlalu besar.".to_string())?;
        let jarr = env
            .new_byte_array(len)
            .map_err(|e| jni_err(env, "new_byte_array", e))?;
        let signed =
            unsafe { std::slice::from_raw_parts(chunk.as_ptr() as *const i8, chunk.len()) };
        env.set_byte_array_region(&jarr, 0, signed)
            .map_err(|e| jni_err(env, "set_byte_array_region", e))?;
        let arr_obj: JObject<'_> = jarr.into();
        let write_res = env
            .call_method(stream, "write", "([B)V", &[JValue::Object(&arr_obj)])
            .map_err(|e| jni_err(env, "OutputStream.write", e));
        let _ = env.delete_local_ref(arr_obj);
        write_res?;
    }
    Ok(())
}

fn launch_share_chooser(
    env: &mut jni::JNIEnv<'_>,
    ctx_obj: &JObject<'_>,
    item_uri: &JObject<'_>,
    filename: &str,
) -> Result<(), String> {
    let action_send = env
        .get_static_field("android/content/Intent", "ACTION_SEND", "Ljava/lang/String;")
        .map_err(|e| jni_err(env, "Intent.ACTION_SEND", e))?
        .l()
        .map_err(|e| jni_err(env, "ACTION_SEND object", e))?;

    let intent = env
        .new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action_send)],
        )
        .map_err(|e| jni_err(env, "new Intent", e))?;

    let jmime = env
        .new_string(XLSX_MIME)
        .map_err(|e| jni_err(env, "new_string mime", e))?;
    let jmime_obj: JObject<'_> = jmime.into();
    let _ = env
        .call_method(
            &intent,
            "setType",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&jmime_obj)],
        )
        .map_err(|e| jni_err(env, "Intent.setType", e))?;

    let extra_stream = env
        .get_static_field("android/content/Intent", "EXTRA_STREAM", "Ljava/lang/String;")
        .map_err(|e| jni_err(env, "Intent.EXTRA_STREAM", e))?
        .l()
        .map_err(|e| jni_err(env, "EXTRA_STREAM object", e))?;
    let _ = env
        .call_method(
            &intent,
            "putExtra",
            "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
            &[JValue::Object(&extra_stream), JValue::Object(item_uri)],
        )
        .map_err(|e| jni_err(env, "Intent.putExtra stream", e))?;

    let extra_subject = env
        .get_static_field(
            "android/content/Intent",
            "EXTRA_SUBJECT",
            "Ljava/lang/String;",
        )
        .map_err(|e| jni_err(env, "Intent.EXTRA_SUBJECT", e))?
        .l()
        .map_err(|e| jni_err(env, "EXTRA_SUBJECT object", e))?;
    let jsubject = env
        .new_string(filename)
        .map_err(|e| jni_err(env, "new_string subject", e))?;
    let jsubject_obj: JObject<'_> = jsubject.into();
    let _ = env
        .call_method(
            &intent,
            "putExtra",
            "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&extra_subject), JValue::Object(&jsubject_obj)],
        )
        .map_err(|e| jni_err(env, "Intent.putExtra subject", e))?;

    let null_label = JObject::null();
    if let Ok(clip) = env
        .call_static_method(
            "android/content/ClipData",
            "newRawUri",
            "(Ljava/lang/CharSequence;Landroid/net/Uri;)Landroid/content/ClipData;",
            &[JValue::Object(&null_label), JValue::Object(item_uri)],
        )
        .and_then(|v| v.l())
    {
        if !clip.is_null() {
            let _ = env.call_method(
                &intent,
                "setClipData",
                "(Landroid/content/ClipData;)V",
                &[JValue::Object(&clip)],
            );
        }
    }

    let _ = env
        .call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(FLAG_GRANT_READ_URI_PERMISSION)],
        )
        .map_err(|e| jni_err(env, "Intent.addFlags", e))?;

    let title = env
        .new_string("Bagikan / Buka Ekspor Excel")
        .map_err(|e| jni_err(env, "new_string title", e))?;
    let title_obj: JObject<'_> = title.into();
    let chooser = env
        .call_static_method(
            "android/content/Intent",
            "createChooser",
            "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
            &[JValue::Object(&intent), JValue::Object(&title_obj)],
        )
        .map_err(|e| jni_err(env, "Intent.createChooser", e))?
        .l()
        .map_err(|e| jni_err(env, "chooser object", e))?;

    let _ = env
        .call_method(
            &chooser,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(FLAG_ACTIVITY_NEW_TASK | FLAG_GRANT_READ_URI_PERMISSION)],
        )
        .map_err(|e| jni_err(env, "chooser.addFlags", e))?;

    env.call_method(
        ctx_obj,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&chooser)],
    )
    .map_err(|e| jni_err(env, "startActivity", e))?;
    Ok(())
}

/// Switches Android Activity orientation between sensor-landscape (fullscreen flipbook)
/// and system default (`SCREEN_ORIENTATION_UNSPECIFIED`).
pub fn set_landscape_fullscreen(enable: bool) {
    let orientation: i32 = if enable { 6 } else { -1 };
    let _ = with_android_env(|env, ctx_obj| {
        let is_activity = env
            .is_instance_of(ctx_obj, "android/app/Activity")
            .map_err(|e| jni_err(env, "is_instance_of Activity", e))?;
        if !is_activity {
            return Ok(());
        }
        env.call_method(
            ctx_obj,
            "setRequestedOrientation",
            "(I)V",
            &[JValue::Int(orientation)],
        )
        .map_err(|e| jni_err(env, "setRequestedOrientation", e))?;
        Ok(())
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidInstallOutcome {
    LaunchedInstaller,
    OpenedUnknownSourcesSettings,
}

const APK_MIME: &str = "application/vnd.android.package-archive";
const FILEPROVIDER_AUTHORITY: &str = "id.go.situba.app.fileprovider";

/// Launches Android's system package installer for a downloaded APK via `FileProvider`,
/// or opens the app's "Install unknown apps" permission screen when not yet granted on API 26+.
pub fn install_apk_file(apk_path: &std::path::Path) -> Result<AndroidInstallOutcome, String> {
    if !apk_path.exists() {
        return Err("Berkas APK pembaruan tidak ditemukan.".to_string());
    }
    let path_str = apk_path
        .to_str()
        .ok_or_else(|| "Path berkas APK tidak valid.".to_string())?;

    with_android_env(|env, ctx_obj| {
        let sdk_int = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
            .map_err(|e| jni_err(env, "Build.VERSION.SDK_INT", e))?
            .i()
            .map_err(|e| jni_err(env, "SDK_INT int", e))?;

        if sdk_int >= 26 {
            let pm = env
                .call_method(
                    ctx_obj,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )
                .map_err(|e| jni_err(env, "getPackageManager", e))?
                .l()
                .map_err(|e| jni_err(env, "PackageManager object", e))?;
            if !pm.is_null() {
                let can_install = env
                    .call_method(&pm, "canRequestPackageInstalls", "()Z", &[])
                    .map_err(|e| jni_err(env, "canRequestPackageInstalls", e))?
                    .z()
                    .map_err(|e| jni_err(env, "canRequestPackageInstalls bool", e))?;
                if !can_install {
                    let action = env
                        .new_string("android.settings.MANAGE_UNKNOWN_APP_SOURCES")
                        .map_err(|e| jni_err(env, "new_string settings action", e))?;
                    let pkg_uri_str = env
                        .new_string("package:id.go.situba.app")
                        .map_err(|e| jni_err(env, "new_string package uri", e))?;
                    let pkg_uri_obj: JObject<'_> = pkg_uri_str.into();
                    let uri = env
                        .call_static_method(
                            "android/net/Uri",
                            "parse",
                            "(Ljava/lang/String;)Landroid/net/Uri;",
                            &[JValue::Object(&pkg_uri_obj)],
                        )
                        .map_err(|e| jni_err(env, "Uri.parse package", e))?
                        .l()
                        .map_err(|e| jni_err(env, "Uri object", e))?;
                    let action_obj: JObject<'_> = action.into();
                    let settings_intent = env
                        .new_object(
                            "android/content/Intent",
                            "(Ljava/lang/String;Landroid/net/Uri;)V",
                            &[JValue::Object(&action_obj), JValue::Object(&uri)],
                        )
                        .map_err(|e| jni_err(env, "new Intent MANAGE_UNKNOWN_APP_SOURCES", e))?;
                    let _ = env
                        .call_method(
                            &settings_intent,
                            "addFlags",
                            "(I)Landroid/content/Intent;",
                            &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)],
                        )
                        .map_err(|e| jni_err(env, "settingsIntent.addFlags", e))?;
                    env.call_method(
                        ctx_obj,
                        "startActivity",
                        "(Landroid/content/Intent;)V",
                        &[JValue::Object(&settings_intent)],
                    )
                    .map_err(|e| jni_err(env, "startActivity settings", e))?;
                    return Ok(AndroidInstallOutcome::OpenedUnknownSourcesSettings);
                }
            }
        }

        let jpath = env
            .new_string(path_str)
            .map_err(|e| jni_err(env, "new_string apk_path", e))?;
        let jpath_obj: JObject<'_> = jpath.into();
        let file_obj = env
            .new_object(
                "java/io/File",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&jpath_obj)],
            )
            .map_err(|e| jni_err(env, "new File", e))?;

        let jauth = env
            .new_string(FILEPROVIDER_AUTHORITY)
            .map_err(|e| jni_err(env, "new_string authority", e))?;
        let jauth_obj: JObject<'_> = jauth.into();

        // Load FileProvider through the app ClassLoader so background Tokio threads
        // (whose JNI FindClass uses the system bootstrap loader) can resolve AndroidX classes.
        let loader = env
            .call_method(
                ctx_obj,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                &[],
            )
            .map_err(|e| jni_err(env, "Context.getClassLoader", e))?
            .l()
            .map_err(|e| jni_err(env, "ClassLoader object", e))?;
        if loader.is_null() {
            return Err("ClassLoader aplikasi bernilai null.".to_string());
        }

        let jfp_name = env
            .new_string("androidx.core.content.FileProvider")
            .map_err(|e| jni_err(env, "new_string FileProvider class", e))?;
        let jfp_name_obj: JObject<'_> = jfp_name.into();
        let fp_cls_obj = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&jfp_name_obj)],
            )
            .map_err(|e| jni_err(env, "ClassLoader.loadClass FileProvider", e))?
            .l()
            .map_err(|e| jni_err(env, "FileProvider Class object", e))?;
        if fp_cls_obj.is_null() {
            return Err("Class FileProvider tidak ditemukan.".to_string());
        }
        let fp_class = JClass::from(fp_cls_obj);

        let content_uri = env
            .call_static_method(
                fp_class,
                "getUriForFile",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
                &[
                    JValue::Object(ctx_obj),
                    JValue::Object(&jauth_obj),
                    JValue::Object(&file_obj),
                ],
            )
            .map_err(|e| jni_err(env, "FileProvider.getUriForFile", e))?
            .l()
            .map_err(|e| jni_err(env, "FileProvider Uri object", e))?;
        if content_uri.is_null() {
            return Err("FileProvider mengembalikan URI null.".to_string());
        }

        let action_view = env
            .get_static_field("android/content/Intent", "ACTION_VIEW", "Ljava/lang/String;")
            .map_err(|e| jni_err(env, "Intent.ACTION_VIEW", e))?
            .l()
            .map_err(|e| jni_err(env, "ACTION_VIEW object", e))?;
        let intent = env
            .new_object(
                "android/content/Intent",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&action_view)],
            )
            .map_err(|e| jni_err(env, "new Intent ACTION_VIEW", e))?;

        let jmime = env
            .new_string(APK_MIME)
            .map_err(|e| jni_err(env, "new_string apk mime", e))?;
        let jmime_obj: JObject<'_> = jmime.into();
        let _ = env
            .call_method(
                &intent,
                "setDataAndType",
                "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&content_uri), JValue::Object(&jmime_obj)],
            )
            .map_err(|e| jni_err(env, "Intent.setDataAndType", e))?;

        let null_label = JObject::null();
        if let Ok(clip) = env
            .call_static_method(
                "android/content/ClipData",
                "newRawUri",
                "(Ljava/lang/CharSequence;Landroid/net/Uri;)Landroid/content/ClipData;",
                &[JValue::Object(&null_label), JValue::Object(&content_uri)],
            )
            .and_then(|v| v.l())
        {
            if !clip.is_null() {
                let _ = env.call_method(
                    &intent,
                    "setClipData",
                    "(Landroid/content/ClipData;)V",
                    &[JValue::Object(&clip)],
                );
            }
        }

        let _ = env
            .call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(FLAG_ACTIVITY_NEW_TASK | FLAG_GRANT_READ_URI_PERMISSION)],
            )
            .map_err(|e| jni_err(env, "Intent.addFlags", e))?;

        env.call_method(
            ctx_obj,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )
        .map_err(|e| jni_err(env, "startActivity APK install", e))?;

        Ok(AndroidInstallOutcome::LaunchedInstaller)
    })
}
