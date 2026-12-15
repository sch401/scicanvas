"""Build Windows x64 packages with WiX and an optional Inno Setup wizard."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tarfile
import urllib.request
import uuid
import xml.etree.ElementTree as ET
import zipfile

import third_party

ROOT = Path(__file__).resolve().parents[1]
WIX = "http://wixtoolset.org/schemas/v4/wxs"
ET.register_namespace("", WIX)
NAMESPACE = uuid.UUID("b23a1965-9d4c-45e7-9549-71e074996f32")


def element(parent, name, **attrs):
    return ET.SubElement(parent, f"{{{WIX}}}{name}", attrs)


def identifier(prefix, value):
    return prefix + hashlib.sha256(value.encode("utf-8")).hexdigest()[:24]


def payload(stage, output):
    include = ET.Element(f"{{{WIX}}}Include")
    fragment = element(include, "Fragment")
    local = element(fragment, "StandardDirectory", Id="LocalAppDataFolder")
    programs = element(local, "Directory", Id="UserPrograms", Name="Programs")
    root = element(programs, "Directory", Id="INSTALLFOLDER", Name="SciCanvas")
    menu = element(fragment, "StandardDirectory", Id="ProgramMenuFolder")
    element(menu, "Directory", Id="SciCanvasMenu", Name="SciCanvas")
    directories = {Path("."): ("INSTALLFOLDER", root)}
    for path in sorted(stage.rglob("*")):
        if not path.is_dir():
            continue
        relative = path.relative_to(stage)
        parent = directories[relative.parent][1]
        ident = identifier("D", relative.as_posix())
        directories[relative] = (ident, element(parent, "Directory", Id=ident, Name=path.name))
    group = element(fragment, "ComponentGroup", Id="Payload")
    for path in sorted(stage.rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(stage)
        key = relative.as_posix()
        ident = identifier("C", key)
        component = element(group, "Component", Id=ident, Guid=str(uuid.uuid5(NAMESPACE, key)),
                            Directory=directories[relative.parent][0])
        file_id = "MainExe" if key == "SciCanvas.exe" else identifier("F", key)
        element(component, "File", Id=file_id, Source=str(path), Name=path.name)
        element(component, "RegistryValue", Root="HKCU", Key=r"Software\SciCanvas\InstalledFiles",
                Name=ident, Type="integer", Value="1", KeyPath="yes")
        if file_id == "MainExe":
            element(component, "RegistryValue", Root="HKCU", Key=r"Software\SciCanvas\Installer",
                    Name="InstallDir", Type="string", Value="[INSTALLFOLDER]")
            element(component, "Shortcut", Id="StartMenuShortcut", Directory="SciCanvasMenu",
                    Name="SciCanvas", Target="[#MainExe]", WorkingDirectory="INSTALLFOLDER", Icon="ProductIcon", IconIndex="0")
            element(component, "RemoveFolder", Id="RemoveSciCanvasMenu", Directory="SciCanvasMenu", On="uninstall")
            for extension, progid in [("scv", "SciCanvas.Project"), ("scgt", "SciCanvas.GraphTemplate"),
                                      ("scfn", "SciCanvas.FitFunction")]:
                element(component, "RegistryValue", Root="HKCU", Key=rf"Software\Classes\.{extension}",
                        Type="string", Value=progid)
                element(component, "RegistryValue", Root="HKCU", Key=rf"Software\Classes\{progid}\DefaultIcon",
                        Type="string", Value='"[#MainExe]",0')
                element(component, "RegistryValue", Root="HKCU", Key=rf"Software\Classes\{progid}\shell\open\command",
                        Type="string", Value='"[#MainExe]" "%1"')
    ET.ElementTree(include).write(output, encoding="utf-8", xml_declaration=True)


UI_VERSION = "5.0.2"
UI_COMMIT = "aa65968c419420d32e3e1b647aea0082f5ca5b78"
UI_SOURCE_SHA256 = "9902f552b00a100a07f33c82eb3052d870a2e5cafce1548c543b8ea467eab474"


def ui_resources(wix):
    cache = ROOT / "target/tools/wix-ui"
    cache.mkdir(parents=True, exist_ok=True)
    extension = cache / f".wix/extensions/WixToolset.UI.wixext/{UI_VERSION}/wixext5/WixToolset.UI.wixext.dll"
    if not extension.exists():
        subprocess.run([wix, "extension", "add", f"WixToolset.UI.wixext/{UI_VERSION}"], cwd=cache, check=True)
    source = cache / "wix-source-aa65968c.tar.gz"
    if not source.exists():
        with urllib.request.urlopen(f"https://codeload.github.com/wixtoolset/wix/tar.gz/{UI_COMMIT}", timeout=60) as response:
            source.write_bytes(response.read())
    if hashlib.sha256(source.read_bytes()).hexdigest() != UI_SOURCE_SHA256:
        raise ValueError("WiX UI source archive checksum mismatch")
    return extension, source


def include_ui_source(stage, source):
    directory = stage / "licenses/wix-ui"
    directory.mkdir(parents=True)
    shutil.copyfile(source, directory / "source.tar.gz")
    with tarfile.open(source, "r:gz") as archive:
        with archive.extractfile(f"wix-{UI_COMMIT}/LICENSE.TXT") as original:
            (directory / "LICENSE.txt").write_bytes(original.read())
    (directory / "README.txt").write_text(
        f"WiX Toolset UI Extension {UI_VERSION}\nCopyright (c) .NET Foundation and contributors.\n"
        f"License: MS-RL; original license and corresponding source are provided here.\n"
        f"Source: https://github.com/wixtoolset/wix/tree/{UI_COMMIT}\n", encoding="utf-8")



INNO_VERSION = "6.7.4"
INNO_TAG = "is-6_7_4"
INNO_SHA256 = "a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c"
CHINESE_SHA256 = "7d544b9bb1d142cfa11f2e5d3cc8abe2e55f8e066c5124e3772675aa236e1278"


def fetch_tool(path, url, digest):
    if not path.exists():
        with urllib.request.urlopen(url, timeout=120) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f"Unexpected download for {path.name}")
        path.write_bytes(data)
    elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f"Unexpected tool checksum for {path.name}")


def setup_compiler():
    cache = ROOT / "target/tools" / f"inno-{INNO_VERSION}"
    cache.mkdir(parents=True, exist_ok=True)
    compiler = cache / "bin/ISCC.exe"
    if not compiler.exists():
        setup = cache / f"innosetup-{INNO_VERSION}.exe"
        fetch_tool(setup, f"https://github.com/jrsoftware/issrc/releases/download/{INNO_TAG}/{setup.name}", INNO_SHA256)
        subprocess.run([str(setup), "/PORTABLE=1", "/CURRENTUSER", "/VERYSILENT", "/SUPPRESSMSGBOXES",
                        "/NORESTART", "/NOICONS", "/SP-", f"/DIR={compiler.parent}"], check=True,
                       creationflags=subprocess.CREATE_NO_WINDOW)
    language = cache / "ChineseSimplified.isl"
    fetch_tool(language, f"https://raw.githubusercontent.com/jrsoftware/issrc/{INNO_TAG}/Files/Languages/Unofficial/{language.name}",
               CHINESE_SHA256)
    return compiler, language


def msi_background(output):
    # MSI 需要整幅白色对话框背景。EXE 直接使用高分辨率侧栏。
    script = r"""
Add-Type -AssemblyName System.Drawing
$art = [System.Drawing.Bitmap]::new($env:SCICANVAS_ART)
$page = [System.Drawing.Bitmap]::new(493, 312, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$g = [System.Drawing.Graphics]::FromImage($page)
$g.Clear([System.Drawing.Color]::White)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
$g.DrawImage($art, 0, 0, 164, 312)
$page.Save($env:SCICANVAS_DIALOG, [System.Drawing.Imaging.ImageFormat]::Bmp)
$g.Dispose()
$page.Dispose()
$art.Dispose()
"""
    subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
                   env={**os.environ, "SCICANVAS_ART": str(ROOT / "installer/assets/dialog.bmp"),
                        "SCICANVAS_DIALOG": str(output)}, check=True, creationflags=subprocess.CREATE_NO_WINDOW)


# EXE 只负责交互。文件、升级、快捷方式及卸载均由同一份 MSI 管理。
SETUP_SCRIPT = r"""
[Setup]
AppId=SciCanvas.Windows.Setup
AppName=SciCanvas
AppVersion=@VERSION@
AppVerName=SciCanvas @VERSION@
AppPublisher=SciCanvas
AppPublisherURL=https://github.com/sch401/scicanvas
VersionInfoDescription=SciCanvas 安装向导
VersionInfoVersion=@VERSION@.0
DefaultDirName={localappdata}\Programs\SciCanvas
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
UsePreviousAppDir=no
UsePreviousTasks=no
DirExistsWarning=no
Uninstallable=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=@ASSETS@\product.ico
WizardStyle=modern dynamic windows11
WizardSizePercent=115,112
WizardBackColor=#FFFFFF
WizardBackColorDynamicDark=#20242D
WizardImageFile=@ASSETS@\dialog.bmp
WizardSmallImageFile=@ASSETS@\product.png
WizardImageStretch=yes
LicenseFile=@ASSETS@\license.rtf
OutputDir=@DEST@
OutputBaseFilename=SciCanvas-Setup-@VERSION@-windows-x64
Compression=none
DiskSpanning=no
ExtraDiskSpaceRequired=@SIZE@
CloseApplications=no
RestartApplications=no
ChangesAssociations=yes
DisableStartupPrompt=yes

[Languages]
Name: "zhcn"; MessagesFile: "@LANG@"

[LangOptions]
DialogFontName=Microsoft YaHei UI
DialogFontSize=9
WelcomeFontName=Microsoft YaHei UI
WelcomeFontSize=15

[Messages]
SetupWindowTitle=SciCanvas 安装向导
WelcomeLabel1=欢迎安装 SciCanvas
WelcomeLabel2=版本 @VERSION@    ·    Windows 64 位%n%n用 SciCanvas 整理实验数据、拟合曲线并绘制论文插图。%n安装包内含可直接打开的示例项目。%n%n如果正在使用 SciCanvas，请先保存项目并退出。
ClickNext=点击“下一步”继续。
ButtonBack=上一步(&B)
ButtonNext=下一步(&N)
ButtonFinish=完成(&F)
WizardLicense=使用许可
LicenseLabel=请阅读 SciCanvas 的使用许可。
LicenseLabel3=接受许可后，点击“下一步”继续。
WizardSelectDir=选择安装位置
SelectDirDesc=SciCanvas 将安装到当前 Windows 用户的目录。
SelectDirLabel3=安装目录
SelectDirBrowseLabel=如需更改位置，请点击“浏览”。
WizardSelectTasks=快捷方式
SelectTasksDesc=选择如何打开 SciCanvas。
SelectTasksLabel2=安装程序会自动添加开始菜单快捷方式。
WizardReady=准备安装
ReadyLabel1=即将安装 SciCanvas @VERSION@。
ReadyLabel2a=请确认安装位置和快捷方式，然后点击“安装”。
FinishedHeadingLabel=SciCanvas 已安装
FinishedLabelNoIcons=现在可以从开始菜单启动 SciCanvas。%n%n安装目录的 samples 文件夹中提供了示例项目。
FinishedLabel=现在可以从开始菜单启动 SciCanvas。%n%n安装目录的 samples 文件夹中提供了示例项目。
BeveledLabel=

[Tasks]
Name: "desktopicon"; Description: "在桌面创建 SciCanvas 快捷方式"; Flags: unchecked

[Files]
Source: "@MSI@"; DestName: "SciCanvas.msi"; Flags: dontcopy

[Run]
Filename: "{app}\SciCanvas.exe"; Description: "启动 SciCanvas"; Flags: postinstall nowait skipifsilent

[Code]
var
  Progress: TOutputMarqueeProgressWizardPage;
  Installing: Boolean;

procedure InitializeWizard;
var
  Previous: String;
  Desktop: Cardinal;
begin
  with WizardForm do begin
    WelcomeLabel1.Left := WelcomeLabel1.Left + ScaleX(12);
    WelcomeLabel1.Width := WelcomeLabel1.Width - ScaleX(12);
    WelcomeLabel1.Top := WelcomeLabel1.Top + ScaleY(10);
    WelcomeLabel2.Left := WelcomeLabel1.Left;
    WelcomeLabel2.Width := WelcomeLabel1.Width;
    WelcomeLabel2.Top := WelcomeLabel2.Top + ScaleY(6);
    WizardSmallBitmapImage.Left := WizardSmallBitmapImage.Left - ScaleX(6);
    WizardSmallBitmapImage.Top := ScaleY(9);
    WizardSmallBitmapImage.Width := ScaleX(34);
    WizardSmallBitmapImage.Height := ScaleY(34);
    PageNameLabel.Font.Size := 11;
    PageDescriptionLabel.Left := PageNameLabel.Left;
    PageDescriptionLabel.Top := PageDescriptionLabel.Top + ScaleY(3);
  end;
  if RegQueryStringValue(HKCU, 'Software\SciCanvas\Installer', 'InstallDir', Previous) and
     (ExpandConstant('{param:DIR|}') = '') then
    WizardForm.DirEdit.Text := Previous;
  if RegQueryDWordValue(HKCU, 'Software\SciCanvas\Installer', 'DesktopShortcut', Desktop) and
     (Desktop = 1) and not WizardSilent then
    WizardSelectTasks('desktopicon');
  Progress := CreateOutputMarqueeProgressPage('正在安装 SciCanvas', '正在为当前用户配置应用和示例项目。');
end;

procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  if Installing then begin
    Cancel := False;
    Confirm := False;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Params, Shortcut: String;
  Status: Integer;
begin
  Result := '';
  Installing := True;
  try
    Progress.Show;
    Progress.Animate;
    Progress.SetText('正在解压安装文件…', '');
    ExtractTemporaryFile('SciCanvas.msi');
    if WizardIsTaskSelected('desktopicon') then Shortcut := '1' else Shortcut := '0';
    Params := '/i "' + ExpandConstant('{tmp}\SciCanvas.msi') +
      '" /qn /norestart INSTALLFOLDER="' + WizardDirValue + '" DESKTOPSHORTCUT=' + Shortcut;
    Progress.SetText('正在安装程序并注册项目文件…', WizardDirValue);
    if not Exec(ExpandConstant('{sys}\msiexec.exe'), Params, '', SW_HIDE, ewWaitUntilTerminated, Status) then
      Result := '无法启动 Windows Installer。' + SysErrorMessage(Status)
    else if Status = 3010 then NeedsRestart := True
    else if Status = 1618 then Result := '另一项安装正在进行。请等待它完成后重试。'
    else if Status <> 0 then Result := Format('Windows Installer 返回错误 %d。请关闭 SciCanvas 并检查安装目录。', [Status]);
  finally
    Progress.Hide;
    Installing := False;
  end;
end;
"""


def build_setup(msi, version, temporary, installed_bytes):
    compiler, language = setup_compiler()
    script = temporary / "SciCanvas.iss"
    source = SETUP_SCRIPT
    for key, value in {"VERSION": version, "DEST": msi.parent, "MSI": msi, "SIZE": installed_bytes,
                       "ASSETS": ROOT / "installer/assets", "LANG": language}.items():
        source = source.replace(f"@{key}@", str(value))
    script.write_text(source, encoding="utf-8-sig")
    subprocess.run([str(compiler), "/Qp", str(script)], cwd=temporary, check=True)
    return msi.parent / f"SciCanvas-Setup-{version}-windows-x64.exe"


def write_checksums(files):
    lines = []
    for path in sorted(files):
        with path.open("rb") as stream:
            lines.append(f"{hashlib.file_digest(stream, 'sha256').hexdigest()}  {path.name}\n")
    (files[0].parent / "SHA256SUMS.txt").write_text("".join(lines), encoding="utf-8", newline="\n")
    print("".join(lines), end="")


def main():
    if sys.platform != "win32":
        raise SystemExit("MSI builds require Windows")
    wix = shutil.which("wix")
    if wix is None:
        raise SystemExit("Install WiX 5.0.2 and add wix to PATH")
    installed = subprocess.check_output([wix, "--version"], text=True).strip()
    if not installed.startswith("5.0.2+"):
        raise SystemExit(f"WiX 5.0.2 required; found {installed}")
    extension, ui_source = ui_resources(wix)
    subprocess.run([sys.executable, "tools/package_release.py"], cwd=ROOT, check=True)
    version = third_party.tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    destination = ROOT / "target/releases"
    archive = destination / f"SciCanvas-{version}-windows-x64.zip"
    target = destination / f"SciCanvas-{version}-windows-x64.msi"
    with tempfile.TemporaryDirectory(prefix="msi-", dir=destination) as temp:
        temporary = Path(temp)
        with zipfile.ZipFile(archive) as z:
            z.extractall(temporary)
        stage = temporary / f"SciCanvas-{version}-windows-x64"
        shutil.copytree(ROOT / "samples", stage / "samples")
        include_ui_source(stage, ui_source)
        generated = temporary / "payload.wxi"
        payload(stage, generated)
        dialog = temporary / "dialog.bmp"
        msi_background(dialog)
        subprocess.run([wix, "build", str(ROOT / "installer/scicanvas.wxs"), "-arch", "x64", "-culture", "zh-CN",
                        "-ext", str(extension), "-d", f"InstallerAssets={ROOT / 'installer/assets'}",
                        "-d", f"DialogImage={dialog}", "-d", f"Version={version}", "-d", f"Payload={generated}", "-o", str(target)],
                       cwd=ROOT, check=True)
        files = [archive, target]
        if "--setup" in sys.argv:
            size = sum(f.stat().st_size for f in stage.rglob("*") if f.is_file())
            files.append(build_setup(target, version, temporary, size))
    write_checksums(files)


if __name__ == "__main__":
    main()
