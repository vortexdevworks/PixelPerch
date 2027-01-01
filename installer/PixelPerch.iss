; PixelPerch kurulumu. Inno Setup 7.1.1+
[Setup]
AppName=PixelPerch
AppVersion=1.4.3
AppPublisher=vortexdevworks
DefaultDirName={autopf}\PixelPerch
PrivilegesRequired=admin
UsedUserAreasWarning=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\pixelperch.exe
DisableProgramGroupPage=yes
DisableWelcomePage=no
;LicenseFile=..\LICENSE
OutputDir=output
OutputBaseFilename=setup
Compression=lzma2/ultra64
SolidCompression=yes
SetupIconFile=innosetup.ico
ShowLanguageDialog=no
WizardStyle=modern dark hidebevels
WizardBackColor=#0D1220
WizardImageBackColor=#151E32
WizardSmallImageBackColor=#151E32
WizardSizePercent=110
WizardImageFile=pixelperch_wizard_intl.bmp
WizardSmallImageFile=pixelperch_small_intl.bmp

; Uygulamanin dilleri. Bazi ceviriler her Inno Setup surumunde bulunmaz; dosyasi olmayan atlanir.
; Ingilizce ilk sirada: eslesen dil yoksa o secilir.
#define Has_tr FileExists(CompilerPath + "Languages\Turkish.isl")
#define Has_de FileExists(CompilerPath + "Languages\German.isl")
#define Has_es FileExists(CompilerPath + "Languages\Spanish.isl")
#define Has_fr FileExists(CompilerPath + "Languages\French.isl")
#define Has_he FileExists(CompilerPath + "Languages\Hebrew.isl")
#define Has_hi FileExists(CompilerPath + "Languages\Hindi.isl")
#define Has_ja FileExists(CompilerPath + "Languages\Japanese.isl")
#define Has_ko FileExists(CompilerPath + "Languages\Korean.isl")
#define Has_ptbr FileExists(CompilerPath + "Languages\BrazilianPortuguese.isl")
#define Has_ru FileExists(CompilerPath + "Languages\Russian.isl")
#define Has_vi FileExists(CompilerPath + "Languages\Vietnamese.isl")
#define Has_zhcn FileExists(CompilerPath + "Languages\ChineseSimplified.isl")
#define Has_zhtw FileExists(CompilerPath + "Languages\ChineseTraditional.isl")

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
#if Has_tr
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
#else
#pragma warning "Languages\Turkish.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_de
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
#else
#pragma warning "Languages\German.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_es
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
#else
#pragma warning "Languages\Spanish.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_fr
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
#else
#pragma warning "Languages\French.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_he
Name: "he"; MessagesFile: "compiler:Languages\Hebrew.isl"
#else
#pragma warning "Languages\Hebrew.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_hi
Name: "hi"; MessagesFile: "compiler:Languages\Hindi.isl"
#else
#pragma warning "Languages\Hindi.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_ja
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
#else
#pragma warning "Languages\Japanese.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_ko
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
#else
#pragma warning "Languages\Korean.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_ptbr
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
#else
#pragma warning "Languages\BrazilianPortuguese.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_ru
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
#else
#pragma warning "Languages\Russian.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_vi
Name: "vi"; MessagesFile: "compiler:Languages\Vietnamese.isl"
#else
#pragma warning "Languages\Vietnamese.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_zhcn
Name: "zhcn"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
#else
#pragma warning "Languages\ChineseSimplified.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif
#if Has_zhtw
Name: "zhtw"; MessagesFile: "compiler:Languages\ChineseTraditional.isl"
#else
#pragma warning "Languages\ChineseTraditional.isl bulunamadi, bu dil kuruluma eklenmedi"
#endif

[Messages]
en.WelcomeLabel1=Welcome to PixelPerch Setup
en.WelcomeLabel2=PixelPerch is ready to be installed on your computer.%n%nThis is a modified, unofficial version of the PixelPerch project by Rover1218.
en.FinishedHeadingLabel=Setup complete!
en.FinishedLabelNoIcons=PixelPerch has been installed.
en.FinishedLabel=PixelPerch has been installed.
#if Has_tr
tr.WelcomeLabel1=PixelPerch kurulumuna hoş geldin
tr.WelcomeLabel2=PixelPerch bilgisayarına kurulmaya hazır.%n%nBu, Rover1218'in PixelPerch projesinin değiştirilmiş, resmi olmayan bir sürümüdür.
tr.FinishedHeadingLabel=Kurulum tamamlandı!
tr.FinishedLabelNoIcons=PixelPerch kuruldu.
tr.FinishedLabel=PixelPerch kuruldu.
#endif
#if Has_de
de.WelcomeLabel1=Willkommen beim PixelPerch-Setup
de.WelcomeLabel2=PixelPerch kann jetzt auf Ihrem Computer installiert werden.%n%nDies ist eine geänderte, inoffizielle Version des PixelPerch-Projekts von Rover1218.
de.FinishedHeadingLabel=Installation abgeschlossen!
de.FinishedLabelNoIcons=PixelPerch wurde installiert.
de.FinishedLabel=PixelPerch wurde installiert.
#endif
#if Has_es
es.WelcomeLabel1=Te damos la bienvenida a la instalación de PixelPerch
es.WelcomeLabel2=PixelPerch está listo para instalarse en tu equipo.%n%nEsta es una versión modificada y no oficial del proyecto PixelPerch de Rover1218.
es.FinishedHeadingLabel=¡Instalación completada!
es.FinishedLabelNoIcons=PixelPerch se ha instalado.
es.FinishedLabel=PixelPerch se ha instalado.
#endif
#if Has_fr
fr.WelcomeLabel1=Bienvenue dans l’installation de PixelPerch
fr.WelcomeLabel2=PixelPerch est prêt à être installé sur votre ordinateur.%n%nIl s’agit d’une version modifiée et non officielle du projet PixelPerch de Rover1218.
fr.FinishedHeadingLabel=Installation terminée !
fr.FinishedLabelNoIcons=PixelPerch a été installé.
fr.FinishedLabel=PixelPerch a été installé.
#endif
#if Has_he
he.WelcomeLabel1=ברוכים הבאים להתקנת PixelPerch
he.WelcomeLabel2=‏PixelPerch מוכן להתקנה במחשב שלך.%n%nזוהי גרסה ששונתה ואינה רשמית של פרויקט PixelPerch מאת Rover1218.
he.FinishedHeadingLabel=ההתקנה הושלמה!
he.FinishedLabelNoIcons=‏PixelPerch הותקן.
he.FinishedLabel=‏PixelPerch הותקן.
#endif
#if Has_hi
hi.WelcomeLabel1=PixelPerch सेटअप में आपका स्वागत है
hi.WelcomeLabel2=PixelPerch आपके कंप्यूटर पर इंस्टॉल होने के लिए तैयार है।%n%nयह Rover1218 के PixelPerch प्रोजेक्ट का संशोधित, अनौपचारिक संस्करण है।
hi.FinishedHeadingLabel=सेटअप पूरा हुआ!
hi.FinishedLabelNoIcons=PixelPerch इंस्टॉल हो गया है।
hi.FinishedLabel=PixelPerch इंस्टॉल हो गया है।
#endif
#if Has_ja
ja.WelcomeLabel1=PixelPerch セットアップへようこそ
ja.WelcomeLabel2=PixelPerch をコンピューターにインストールする準備ができました。%n%nこれは Rover1218 の PixelPerch プロジェクトを改変した非公式版です。
ja.FinishedHeadingLabel=セットアップが完了しました！
ja.FinishedLabelNoIcons=PixelPerch がインストールされました。
ja.FinishedLabel=PixelPerch がインストールされました。
#endif
#if Has_ko
ko.WelcomeLabel1=PixelPerch 설치를 시작합니다
ko.WelcomeLabel2=PixelPerch를 컴퓨터에 설치할 준비가 되었습니다.%n%n이 프로그램은 Rover1218의 PixelPerch 프로젝트를 수정한 비공식 버전입니다.
ko.FinishedHeadingLabel=설치가 완료되었습니다!
ko.FinishedLabelNoIcons=PixelPerch가 설치되었습니다.
ko.FinishedLabel=PixelPerch가 설치되었습니다.
#endif
#if Has_ptbr
ptbr.WelcomeLabel1=Bem-vindo à instalação do PixelPerch
ptbr.WelcomeLabel2=O PixelPerch está pronto para ser instalado no seu computador.%n%nEsta é uma versão modificada e não oficial do projeto PixelPerch de Rover1218.
ptbr.FinishedHeadingLabel=Instalação concluída!
ptbr.FinishedLabelNoIcons=O PixelPerch foi instalado.
ptbr.FinishedLabel=O PixelPerch foi instalado.
#endif
#if Has_ru
ru.WelcomeLabel1=Вас приветствует установка PixelPerch
ru.WelcomeLabel2=Всё готово для установки PixelPerch на ваш компьютер.%n%nЭто изменённая неофициальная версия проекта PixelPerch (автор Rover1218).
ru.FinishedHeadingLabel=Установка завершена!
ru.FinishedLabelNoIcons=PixelPerch установлен.
ru.FinishedLabel=PixelPerch установлен.
#endif
#if Has_vi
vi.WelcomeLabel1=Chào mừng bạn đến với trình cài đặt PixelPerch
vi.WelcomeLabel2=PixelPerch đã sẵn sàng để cài đặt trên máy tính của bạn.%n%nĐây là phiên bản không chính thức, đã được chỉnh sửa từ dự án PixelPerch của Rover1218.
vi.FinishedHeadingLabel=Cài đặt hoàn tất!
vi.FinishedLabelNoIcons=PixelPerch đã được cài đặt.
vi.FinishedLabel=PixelPerch đã được cài đặt.
#endif
#if Has_zhcn
zhcn.WelcomeLabel1=欢迎使用 PixelPerch 安装向导
zhcn.WelcomeLabel2=PixelPerch 已准备好安装到您的电脑。%n%n这是 Rover1218 的 PixelPerch 项目的修改版（非官方）。
zhcn.FinishedHeadingLabel=安装完成！
zhcn.FinishedLabelNoIcons=PixelPerch 已安装。
zhcn.FinishedLabel=PixelPerch 已安装。
#endif
#if Has_zhtw
zhtw.WelcomeLabel1=歡迎使用 PixelPerch 安裝精靈
zhtw.WelcomeLabel2=PixelPerch 已準備好安裝到您的電腦。%n%n這是 Rover1218 的 PixelPerch 專案的修改版（非官方）。
zhtw.FinishedHeadingLabel=安裝完成！
zhtw.FinishedLabelNoIcons=PixelPerch 已安裝。
zhtw.FinishedLabel=PixelPerch 已安裝。
#endif

[CustomMessages]
en.UninstallTitle=PixelPerch Uninstaller
en.UninstallQuestion=Are you sure you want to completely remove PixelPerch and all of its components?%nDeveloper: vortexdevworks
#if Has_tr
tr.UninstallTitle=PixelPerch kaldırma yardımcısı
tr.UninstallQuestion=PixelPerch uygulamasını tüm bileşenleri ile birlikte tamamen kaldırmak istediğinize emin misiniz?%nGeliştirici: vortexdevworks
#endif
#if Has_de
de.UninstallTitle=PixelPerch deinstallieren
de.UninstallQuestion=Möchten Sie PixelPerch mit allen Komponenten wirklich vollständig entfernen?%nEntwickler: vortexdevworks
#endif
#if Has_es
es.UninstallTitle=Desinstalar PixelPerch
es.UninstallQuestion=¿Seguro que quieres quitar por completo PixelPerch y todos sus componentes?%nDesarrollador: vortexdevworks
#endif
#if Has_fr
fr.UninstallTitle=Désinstaller PixelPerch
fr.UninstallQuestion=Voulez-vous vraiment supprimer complètement PixelPerch et tous ses composants ?%nDéveloppeur : vortexdevworks
#endif
#if Has_he
he.UninstallTitle=הסרת PixelPerch
he.UninstallQuestion=להסיר לחלוטין את PixelPerch ואת כל הרכיבים שלו?%nמפתח: vortexdevworks
#endif
#if Has_hi
hi.UninstallTitle=PixelPerch अनइंस्टॉल करें
hi.UninstallQuestion=क्या आप वाकई PixelPerch और उसके सभी घटकों को पूरी तरह हटाना चाहते हैं?%nडेवलपर: vortexdevworks
#endif
#if Has_ja
ja.UninstallTitle=PixelPerch のアンインストール
ja.UninstallQuestion=PixelPerch とそのすべてのコンポーネントを完全に削除してもよろしいですか？%n開発者: vortexdevworks
#endif
#if Has_ko
ko.UninstallTitle=PixelPerch 제거
ko.UninstallQuestion=PixelPerch와 모든 구성 요소를 완전히 제거하시겠습니까?%n개발자: vortexdevworks
#endif
#if Has_ptbr
ptbr.UninstallTitle=Desinstalar o PixelPerch
ptbr.UninstallQuestion=Tem certeza de que deseja remover completamente o PixelPerch e todos os seus componentes?%nDesenvolvedor: vortexdevworks
#endif
#if Has_ru
ru.UninstallTitle=Удаление PixelPerch
ru.UninstallQuestion=Вы действительно хотите полностью удалить PixelPerch и все его компоненты?%nРазработчик: vortexdevworks
#endif
#if Has_vi
vi.UninstallTitle=Gỡ cài đặt PixelPerch
vi.UninstallQuestion=Bạn có chắc muốn gỡ hoàn toàn PixelPerch và tất cả thành phần của nó không?%nNhà phát triển: vortexdevworks
#endif
#if Has_zhcn
zhcn.UninstallTitle=卸载 PixelPerch
zhcn.UninstallQuestion=确定要彻底删除 PixelPerch 及其所有组件吗？%n开发者：vortexdevworks
#endif
#if Has_zhtw
zhtw.UninstallTitle=解除安裝 PixelPerch
zhtw.UninstallQuestion=確定要完全移除 PixelPerch 及其所有元件嗎？%n開發者：vortexdevworks
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"

[Dirs]
; Program ayarlarini yanindaki data klasorune yazar.
Name: "{app}\data"; Permissions: users-modify

[Files]
; Kurulum penceresinin basligi ve gorev cubugu icin; diske kurulmaz.
Source: "innosetup.ico"; Flags: dontcopy
Source: "..\app\pixelperch.exe"; DestDir: "{app}"; Flags: ignoreversion
;Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"
Source: "..\res\pixelperch.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\PixelPerch"; Filename: "{app}\pixelperch.exe"
Name: "{autodesktop}\PixelPerch"; Filename: "{app}\pixelperch.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "PixelPerch"; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\pixelperch.exe"; Description: "{cm:LaunchProgram,PixelPerch}"; Flags: nowait postinstall skipifsilent shellexec

[UninstallRun]
Filename: "{app}\pixelperch.exe"; Parameters: "--restore-banners"; Flags: runhidden; RunOnceId: "bantlar"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /F /TN PixelPerch"; Flags: runhidden; RunOnceId: "gorev"

[UninstallDelete]
Type: filesandordirs; Name: "{app}\data"

[Code]
{ Baslik cubugu pencere govdesiyle ayni lacivert (#0D1220), BGR sirasiyla yazilir. Windows 11 gerekir. }
function DwmSetWindowAttribute(Wnd: HWND; Attr: DWORD; var Value: DWORD; Size: DWORD): Integer;
  external 'DwmSetWindowAttribute@dwmapi.dll stdcall setuponly';
function DwmSetWindowAttributeUn(Wnd: HWND; Attr: DWORD; var Value: DWORD; Size: DWORD): Integer;
  external 'DwmSetWindowAttribute@dwmapi.dll stdcall uninstallonly';

procedure ThemeTitle(Wnd: HWND);
var
  Back, Text: DWORD;
begin
  Back := $20120D;
  Text := $FFFFFF;
  if IsUninstaller then
  begin
    DwmSetWindowAttributeUn(Wnd, 35, Back, 4);
    DwmSetWindowAttributeUn(Wnd, 36, Text, 4);
  end
  else
  begin
    DwmSetWindowAttribute(Wnd, 35, Back, 4);
    DwmSetWindowAttribute(Wnd, 36, Text, 4);
  end;
end;

function PrivateExtractIcons(FileName: String; Index, CX, CY: Integer; var Icon: THandle;
  var IconId: Cardinal; Count, Flags: Cardinal): Cardinal;
  external 'PrivateExtractIconsW@user32.dll stdcall';

{ Baslik cubuguna Inno Setup'in urettigi programin kendi ikonunu koyar. }
procedure TitleIcon(Wnd: HWND);
var
  Icon: THandle;
  IconId: Cardinal;
  Source: String;
begin
  if IsUninstaller then
    Source := ExpandConstant('{uninstallexe}')
  else
    Source := ExpandConstant('{srcexe}');
  Icon := 0;
  if (PrivateExtractIcons(Source, 0, ScaleX(16), ScaleY(16), Icon, IconId, 1, 0) = 1)
    and (Icon <> 0) then
    { $80 = WM_SETICON, 0 = kucuk ikon. }
    SendMessage(Wnd, $80, 0, Icon);
end;

{ Kurulum penceresine Inno Setup ikonu: kucuk olan baslikta, buyuk olan gorev cubugunda. }
procedure InnoIcon(Wnd: HWND);
var
  Source: String;
  Icon: THandle;
  IconId: Cardinal;
begin
  ExtractTemporaryFile('innosetup.ico');
  Source := ExpandConstant('{tmp}\innosetup.ico');
  Icon := 0;
  if (PrivateExtractIcons(Source, 0, ScaleX(16), ScaleY(16), Icon, IconId, 1, 0) = 1) and (Icon <> 0) then
    SendMessage(Wnd, $80, 0, Icon);
  Icon := 0;
  if (PrivateExtractIcons(Source, 0, ScaleX(32), ScaleY(32), Icon, IconId, 1, 0) = 1) and (Icon <> 0) then
    SendMessage(Wnd, $80, 1, Icon);
end;

procedure InitializeWizard();
begin
  ThemeTitle(WizardForm.Handle);
  InnoIcon(WizardForm.Handle);
end;

{ Sayfa degisince rengi yeniden uygula. }
procedure CurPageChanged(CurPageID: Integer);
begin
  ThemeTitle(WizardForm.Handle);
end;

procedure InitializeUninstallProgressForm();
var
  Sizes: TArrayOfInteger;
begin
  { Sag ustteki kucuk resim yerine PixelPerch ikonu. }
  SetArrayLength(Sizes, 3);
  Sizes[0] := 32;
  Sizes[1] := 48;
  Sizes[2] := 64;
  InitializeBitmapImageFromIcon(UninstallProgressForm.WizardSmallBitmapImage,
    ExpandConstant('{app}\pixelperch.ico'), $321E15, Sizes);
  ThemeTitle(UninstallProgressForm.Handle);
  TitleIcon(UninstallProgressForm.Handle);
end;

{ Windows'un onay kutusunun basligi boyanamiyor; yerine kendi penceremiz. }
function InitializeUninstall(): Boolean;
var
  Form: TSetupForm;
  Question: TNewStaticText;
  YesButton, NoButton: TNewButton;
  I: Integer;
  Ask: Boolean;
begin
  Result := True;
  Ask := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/ASK') = 0 then
      Ask := True;
  if not Ask then
    exit;

  Form := CreateCustomForm(ScaleX(360), ScaleY(160), True, True);
  try
    Form.Caption := CustomMessage('UninstallTitle');

    Question := TNewStaticText.Create(Form);
    Question.Parent := Form;
    Question.AutoSize := False;
    Question.WordWrap := True;
    Question.SetBounds(ScaleX(20), ScaleY(20), ScaleX(320), ScaleY(88));
    Question.Caption := CustomMessage('UninstallQuestion');

    YesButton := TNewButton.Create(Form);
    YesButton.Parent := Form;
    YesButton.SetBounds(ScaleX(168), ScaleY(122), ScaleX(80), ScaleY(25));
    YesButton.Caption := SetupMessage(msgButtonYes);
    YesButton.ModalResult := mrYes;

    NoButton := TNewButton.Create(Form);
    NoButton.Parent := Form;
    NoButton.SetBounds(ScaleX(260), ScaleY(122), ScaleX(80), ScaleY(25));
    NoButton.Caption := SetupMessage(msgButtonNo);
    NoButton.ModalResult := mrNo;
    NoButton.Cancel := True;

    Form.ActiveControl := NoButton;
    ThemeTitle(Form.Handle);
    TitleIcon(Form.Handle);
    Result := Form.ShowModal() = mrYes;
  finally
    Form.Free();
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  { Acik PixelPerch dosyayi kilitler. }
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM pixelperch.exe /F', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Config: String;
begin
  if CurStep = ssPostInstall then
  begin
    { Kaldirma, Windows'un onay kutusu yerine temali pencereyle sorsun. }
    RegWriteStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\PixelPerch_is1',
      'UninstallString', '"' + ExpandConstant('{uninstallexe}') + '" /SILENT /ASK');
    { Resmi guncelleme, degisikliklerin uzerine yazmasin. }
    Config := ExpandConstant('{app}\data\config.toml');
    if not FileExists(Config) then
      SaveStringToFile(Config, '[general]' + #13#10 + 'updates = false' + #13#10, False);
  end;
end;

{ Once yalnizca asil program kapatilir: gorev cubugunu geri getiren yedek
  surec (--watchdog) calissin. Sonra Dosya Gezgini yeniden baslatilir. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
  PowerShell: String;
begin
  if CurUninstallStep <> usUninstall then
    exit;
  PowerShell := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  Exec(PowerShell, '-NoProfile -Command "Get-CimInstance Win32_Process | Where-Object { $_.Name -eq ''pixelperch.exe'' -and $_.CommandLine -notmatch ''--watchdog'' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }"',
    '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(3000);
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM pixelperch.exe /F', '', SW_HIDE, ewWaitUntilTerminated, Code);

  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM explorer.exe /F', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(3000);
  { Windows kendisi acmadiysa ac. }
  if FindWindowByClassName('Shell_TrayWnd') = 0 then
    Exec(ExpandConstant('{win}\explorer.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;
