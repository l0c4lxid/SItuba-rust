param(
    [ValidateSet("aarch64-linux-android", "x86_64-linux-android")]
    [string]$Target = "aarch64-linux-android"
)

$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$AppDir = Join-Path $RepoRoot "app"
$AndroidRes = Join-Path $AppDir "android-res"
$DxAndroidDir = Join-Path $RepoRoot "target\dx\situba\release\android\app"
$DxAppDir = Join-Path $DxAndroidDir "app"
$DxAppRes = Join-Path $DxAppDir "src\main\res"
$DxJniLibs = Join-Path $DxAppDir "src\main\jniLibs"
$DxManifest = Join-Path $DxAppDir "src\main\AndroidManifest.xml"
$DxGradle = Join-Path $DxAppDir "build.gradle.kts"

$Abi = switch ($Target) {
    "aarch64-linux-android" { "arm64-v8a" }
    "x86_64-linux-android"  { "x86_64" }
}

function Get-WorkspaceVersion {
    $cargoToml = Get-Content -Path (Join-Path $RepoRoot "Cargo.toml") -Raw
    if ($cargoToml -match '(?ms)\[workspace\.package\].*?^\s*version\s*=\s*"([^"]+)"') {
        return $Matches[1].Trim()
    }
    throw "Tidak dapat membaca [workspace.package].version dari Cargo.toml"
}

function Get-AndroidVersionCode([string]$VersionStr) {
    $clean = $VersionStr.Trim().TrimStart('v', 'V')
    if ($clean -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+.*)?$') {
        throw "Format SemVer tidak valid untuk versionCode Android: $VersionStr"
    }
    [int]$major = $Matches[1]
    [int]$minor = $Matches[2]
    [int]$patch = $Matches[3]
    $pre = $Matches[4]
    [int]$offset = 99
    if (-not [string]::IsNullOrEmpty($pre)) {
        $offset = 1
        $parts = $pre.Split('.')
        for ($i = $parts.Length - 1; $i -ge 0; $i--) {
            [int]$parsed = 0
            if ([int]::TryParse($parts[$i], [ref]$parsed)) {
                $offset = [Math]::Min(98, [Math]::Max(1, $parsed))
                break
            }
        }
    }
    return ($major * 1000000) + ($minor * 10000) + ($patch * 100) + $offset
}

$VersionName = if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_VERSION_NAME)) {
    $env:ANDROID_VERSION_NAME.Trim().TrimStart('v', 'V')
} else {
    Get-WorkspaceVersion
}

$VersionCode = if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_VERSION_CODE)) {
    [int]$env:ANDROID_VERSION_CODE
} else {
    Get-AndroidVersionCode $VersionName
}

if (-not $env:ANDROID_HOME) {
    $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA "Android\Sdk"
}
if (-not $env:ANDROID_SDK_ROOT) {
    $env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
}
if (-not $env:ANDROID_NDK_HOME) {
    $env:ANDROID_NDK_HOME = Join-Path $env:ANDROID_HOME "ndk\27.2.12479018"
}
if (-not $env:NDK_HOME) {
    $env:NDK_HOME = $env:ANDROID_NDK_HOME
}
if (-not $env:JAVA_HOME) {
    $env:JAVA_HOME = "C:\Program Files\Microsoft\jdk-17.0.21.103-hotspot"
}

$DxExe = Join-Path $env:USERPROFILE ".cargo\bin\dx.exe"
if (-not (Test-Path $DxExe)) {
    throw "dx.exe tidak ditemukan di $DxExe"
}

$env:PATH = "$(Join-Path $env:USERPROFILE '.cargo\bin');$(Join-Path $env:JAVA_HOME 'bin');$(Join-Path $env:ANDROID_HOME 'platform-tools');$(Join-Path $env:ANDROID_HOME 'cmdline-tools\latest\bin');$env:PATH"

Write-Host "[1/5] Membersihkan jniLibs & ikon lama sebelum dx bundle..."
if (Test-Path $DxJniLibs) {
    Remove-Item -Path $DxJniLibs -Recurse -Force
}
if (Test-Path $DxAppRes) {
    Get-ChildItem -Path $DxAppRes -Recurse -Include "ic_launcher.png","ic_launcher_foreground.png","ic_launcher_background.xml" -ErrorAction SilentlyContinue | Remove-Item -Force
}

Write-Host "[2/5] Menjalankan dx bundle release untuk target $Target ($Abi) v$VersionName (code $VersionCode)..."
Push-Location $AppDir
try {
    & $DxExe bundle --android --release --package-types apk --no-default-features --features mobile --target $Target
    if ($LASTEXITCODE -ne 0) {
        throw "dx bundle gagal dengan exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

Write-Host "[3/5] Menyalin ikon SITUBA & resource FileProvider..."
$StockPaths = @(
    (Join-Path $DxAppRes "drawable\ic_launcher_background.xml"),
    (Join-Path $DxAppRes "drawable-v24\ic_launcher_foreground.xml")
)
foreach ($p in $StockPaths) {
    if (Test-Path $p) {
        Remove-Item -Path $p -Force
    }
}
Get-ChildItem -Path $DxAppRes -Recurse -Filter "ic_launcher.webp" -ErrorAction SilentlyContinue | Remove-Item -Force

Get-ChildItem -Path $AndroidRes -Directory | ForEach-Object {
    $destSub = Join-Path $DxAppRes $_.Name
    New-Item -ItemType Directory -Path $destSub -Force | Out-Null
    Copy-Item -Path (Join-Path $_.FullName "*") -Destination $destSub -Recurse -Force
}

Write-Host "[4/5] Menyesuaikan AndroidManifest.xml (FileProvider) & build.gradle.kts..."
if (Test-Path $DxManifest) {
    $manifestXml = Get-Content -Path $DxManifest -Raw
    if ($manifestXml -notmatch 'id\.go\.situba\.app\.fileprovider') {
        $providerBlock = @"
        <provider
            android:name="androidx.core.content.FileProvider"
            android:authorities="id.go.situba.app.fileprovider"
            android:exported="false"
            android:grantUriPermissions="true">
            <meta-data
                android:name="android.support.FILE_PROVIDER_PATHS"
                android:resource="@xml/update_file_paths" />
        </provider>
    </application>
"@
        $manifestXml = $manifestXml -replace '</application>', $providerBlock
        Set-Content -Path $DxManifest -Value $manifestXml -Encoding UTF8
    }
}

$HasSigning = (
    -not [string]::IsNullOrWhiteSpace($env:ANDROID_KEYSTORE_PATH) -and
    -not [string]::IsNullOrWhiteSpace($env:ANDROID_KEYSTORE_PASSWORD) -and
    -not [string]::IsNullOrWhiteSpace($env:ANDROID_KEY_ALIAS) -and
    -not [string]::IsNullOrWhiteSpace($env:ANDROID_KEY_PASSWORD)
)

$gradleText = Get-Content -Path $DxGradle -Raw
$gradleText = [regex]::Replace($gradleText, 'versionCode\s*=\s*\d+', "versionCode = $VersionCode")
$gradleText = [regex]::Replace($gradleText, 'versionName\s*=\s*"[^"]*"', "versionName = `"$VersionName`"")
$gradleText = [regex]::Replace(
    $gradleText,
    '(getByName\("release"\)\s*\{[^}]*?)isMinifyEnabled\s*=\s*true',
    '${1}isMinifyEnabled = false',
    [System.Text.RegularExpressions.RegexOptions]::Singleline
)

if ($HasSigning) {
    $ksEscaped = $env:ANDROID_KEYSTORE_PATH.Replace('\', '/')
    $spEscaped = $env:ANDROID_KEYSTORE_PASSWORD.Replace('\', '\\').Replace('"', '\"')
    $kaEscaped = $env:ANDROID_KEY_ALIAS.Replace('\', '\\').Replace('"', '\"')
    $kpEscaped = $env:ANDROID_KEY_PASSWORD.Replace('\', '\\').Replace('"', '\"')

    $signingBlock = @"
    signingConfigs {
        create("release") {
            storeFile = file("$ksEscaped")
            storePassword = "$spEscaped"
            keyAlias = "$kaEscaped"
            keyPassword = "$kpEscaped"
        }
    }
    buildTypes {
"@
    if ($gradleText -notmatch 'create\("release"\)') {
        $gradleText = $gradleText -replace 'buildTypes\s*\{', $signingBlock
    }
    if ($gradleText -notmatch 'signingConfig\s*=\s*signingConfigs\.getByName\("release"\)') {
        $gradleText = [regex]::Replace(
            $gradleText,
            '(getByName\("release"\)\s*\{)',
            "`$1`n            signingConfig = signingConfigs.getByName(`"release`")"
        )
    }
}
Set-Content -Path $DxGradle -Value $gradleText -Encoding UTF8

$XmlPathsFile = Join-Path $DxAppRes "xml\update_file_paths.xml"
if (-not (Test-Path $XmlPathsFile)) {
    throw "File resource FileProvider tidak ditemukan: $XmlPathsFile"
}
if (-not (Test-Path $DxManifest) -or -not ((Get-Content -Path $DxManifest -Raw) -match 'id\.go\.situba\.app\.fileprovider')) {
    throw "AndroidManifest.xml tidak berisi provider id.go.situba.app.fileprovider"
}

$GradleTask = if ($HasSigning) { "assembleRelease" } else { "assembleDebug" }
Write-Host "[5/5] Mem-package APK dengan Gradle ($GradleTask)..."
Push-Location $DxAndroidDir
try {
    & ".\gradlew.bat" $GradleTask
    if ($LASTEXITCODE -ne 0) {
        throw "gradlew $GradleTask gagal dengan exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$BuiltApk = if ($HasSigning) {
    Join-Path $DxAppDir "build\outputs\apk\release\app-release.apk"
} else {
    Join-Path $DxAppDir "build\outputs\apk\debug\app-debug.apk"
}

$FinalApk = if (-not [string]::IsNullOrWhiteSpace($env:OUTPUT_APK)) {
    $parent = Split-Path -Parent $env:OUTPUT_APK
    if ($parent) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
    $env:OUTPUT_APK
} else {
    $OutDir = Join-Path $RepoRoot "target\apk-splits\$Abi"
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
    Join-Path $OutDir "situba-$Abi.apk"
}

Copy-Item -Path $BuiltApk -Destination $FinalApk -Force

$Info = Get-Item $FinalApk
Write-Host ("Selesai: {0} ({1:N0} byte / {2:N2} MB)" -f $Info.FullName, $Info.Length, ($Info.Length / 1MB))
