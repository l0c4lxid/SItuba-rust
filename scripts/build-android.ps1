param(
    [ValidateSet("aarch64-linux-android", "x86_64-linux-android")]
    [string]$Target = "aarch64-linux-android"
)

$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$AppDir = Join-Path $RepoRoot "app"
$AndroidRes = Join-Path $AppDir "android-res"
$DxAndroidDir = Join-Path $RepoRoot "target\dx\situba\release\android\app"
$DxAppRes = Join-Path $DxAndroidDir "app\src\main\res"
$DxJniLibs = Join-Path $DxAndroidDir "app\src\main\jniLibs"

$Abi = switch ($Target) {
    "aarch64-linux-android" { "arm64-v8a" }
    "x86_64-linux-android"  { "x86_64" }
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

Write-Host "[1/4] Membersihkan jniLibs & ikon lama sebelum dx bundle..."
if (Test-Path $DxJniLibs) {
    Remove-Item -Path $DxJniLibs -Recurse -Force
}
if (Test-Path $DxAppRes) {
    Get-ChildItem -Path $DxAppRes -Recurse -Include "ic_launcher.png","ic_launcher_foreground.png","ic_launcher_background.xml" -ErrorAction SilentlyContinue | Remove-Item -Force
}

Write-Host "[2/4] Menjalankan dx bundle release untuk target $Target ($Abi)..."
Push-Location $AppDir
try {
    & $DxExe bundle --android --release --package-types apk --no-default-features --features mobile --target $Target
    if ($LASTEXITCODE -ne 0) {
        throw "dx bundle gagal dengan exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

Write-Host "[3/4] Mengganti ikon bawaan Android dengan ikon SITUBA..."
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

Write-Host "[4/4] Mem-package ulang APK dengan Gradle..."
Push-Location $DxAndroidDir
try {
    & ".\gradlew.bat" assembleDebug
    if ($LASTEXITCODE -ne 0) {
        throw "gradlew assembleDebug gagal dengan exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$OutDir = Join-Path $RepoRoot "target\apk-splits\$Abi"
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$BuiltApk = Join-Path $DxAndroidDir "app\build\outputs\apk\debug\app-debug.apk"
$FinalApk = Join-Path $OutDir "situba-$Abi.apk"
Copy-Item -Path $BuiltApk -Destination $FinalApk -Force

$Info = Get-Item $FinalApk
Write-Host ("Selesai: {0} ({1:N0} byte / {2:N2} MB)" -f $Info.FullName, $Info.Length, ($Info.Length / 1MB))
