use jni::objects::{JObject, JString, JValue};
use jni::JavaVM;
use std::path::PathBuf;

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const FLAG_GRANT_READ_URI_PERMISSION: i32 = 0x0000_0001;
const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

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

    let vm = unsafe { JavaVM::from_raw(vm_ptr as _) }
        .map_err(|e| format!("Gagal mengakses JavaVM Android: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Gagal menghubungkan thread JNI: {e}"))?;
    let ctx_obj = unsafe { JObject::from_raw(ctx_ptr as _) };

    let res = f(&mut env, &ctx_obj);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    res
}

fn jni_err(env: &mut jni::JNIEnv<'_>, ctx: &str, err: jni::errors::Error) -> String {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    format!("{ctx}: {err}")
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

/// Opens an HTTP(S) URL in the default Android browser via `Intent.ACTION_VIEW`.
pub fn open_external_url(url: &str) -> Result<(), String> {
    webbrowser::open(url).map_err(|e| format!("Gagal membuka tautan di browser Android: {e}"))
}

/// Saves an exported `.xlsx` workbook to Android Downloads (`Download/SITUBA` on API 29+)
/// and opens the Android Share Sheet chooser when available.
pub fn save_and_share_xlsx(filename: &str, bytes: &[u8]) -> Result<String, String> {
    if let Ok(display_path) = save_and_share_mediastore(filename, bytes) {
        return Ok(display_path);
    }

    let dir = files_dir().unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder ekspor: {e}"))?;
    let path = dir.join(filename);
    std::fs::write(&path, bytes).map_err(|e| format!("Gagal menyimpan berkas ekspor: {e}"))?;
    Ok(path.display().to_string())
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

        let stream = env
            .call_method(
                &resolver,
                "openOutputStream",
                "(Landroid/net/Uri;)Ljava/io/OutputStream;",
                &[JValue::Object(&item_uri)],
            )
            .map_err(|e| jni_err(env, "openOutputStream", e))?
            .l()
            .map_err(|e| jni_err(env, "OutputStream object", e))?;
        if stream.is_null() {
            return Err("openOutputStream mengembalikan null.".to_string());
        }

        let write_result = write_stream_bytes(env, &stream, bytes);
        let _ = env.call_method(&stream, "flush", "()V", &[]);
        let _ = env.call_method(&stream, "close", "()V", &[]);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        write_result?;

        // Best-effort Share Sheet so the user can open/send the Excel file immediately.
        let _ = launch_share_chooser(env, ctx_obj, &item_uri);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }

        Ok(format!("Download/SITUBA/{filename}"))
    })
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
    .map_err(|e| jni_err(env, "ContentValues.put", e))?;
    Ok(())
}

fn write_stream_bytes(
    env: &mut jni::JNIEnv<'_>,
    stream: &JObject<'_>,
    bytes: &[u8],
) -> Result<(), String> {
    let len = i32::try_from(bytes.len()).map_err(|_| "Ukuran berkas terlalu besar.".to_string())?;
    let jarr = env
        .new_byte_array(len)
        .map_err(|e| jni_err(env, "new_byte_array", e))?;
    let signed = unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const i8, bytes.len()) };
    env.set_byte_array_region(&jarr, 0, signed)
        .map_err(|e| jni_err(env, "set_byte_array_region", e))?;
    let arr_obj: JObject<'_> = jarr.into();
    env.call_method(stream, "write", "([B)V", &[JValue::Object(&arr_obj)])
        .map_err(|e| jni_err(env, "OutputStream.write", e))?;
    Ok(())
}

fn launch_share_chooser(
    env: &mut jni::JNIEnv<'_>,
    ctx_obj: &JObject<'_>,
    item_uri: &JObject<'_>,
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
        .map_err(|e| jni_err(env, "Intent.putExtra", e))?;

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
