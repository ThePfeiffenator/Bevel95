; Bevel95's installer (Inno Setup 6). docs/decisions.md, "The installer is Inno Setup".
;
; Inno only unpacks. Bevel95 does everything else in its own code:
;   - before any file is copied, the NEW bevel95.exe (extracted to Inno's temporary folder, with
;     its bevel95.dat) runs `--prepare-install`: it closes the installed copy's open programs after
;     asking, closes the running bar (Windows' taskbar given back) and sets the art file aside;
;     its exit code decides whether the install goes on;
;   - after every file is in place, the installed bevel95.exe runs `--finish-install`: the
;     first-run questions, the desktop shortcuts, the installed-apps entry (Bevel95's own,
;     `...\Uninstall\Bevel95`, whose Uninstall runs `bevel95.exe --uninstall`), Start with Windows,
;     and the bar started through Explorer.
; Inno writes no registry value and no uninstaller of its own, closes no program (Windows' Restart
; Manager would end the bar without giving Windows' taskbar back), and never touches settings.txt
; or any other data file: they are not in its list.
;
; Built by tools\release.ps1:
;   ISCC.exe /DAppVersion=<version> /DSourceDir=<folder of the built programs> /DOutputDir=<folder>
;            /DOutputBase=<file name without .exe> tools\installer\bevel95.iss
; Trials on a scratch place (never the person's own copy): BEVEL95_SETUP_TEST and a scratch
; LOCALAPPDATA in the environment, then
;   Bevel95-<version>.exe /VERYSILENT /SUPPRESSMSGBOXES /DIR="<scratch LOCALAPPDATA>\Bevel95"
; (/SILENT instead of /VERYSILENT shows Bevel95's own questions; /VERYSILENT asks nothing.)

#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=0.1.12 bevel95.iss (tools\release.ps1 does)
#endif
#ifndef SourceDir
  #define SourceDir "..\..\target\release"
#endif
#ifndef OutputDir
  ; (relative to SourceDir, as Inno reads it)
  #define OutputDir "..\installer"
#endif
#ifndef OutputBase
  #define OutputBase "Bevel95-" + AppVersion
#endif

[Setup]
AppId={{6E0B5C2A-95B5-4E1D-9A57-BE7E1950A95A}
AppName=Bevel95
AppVersion={#AppVersion}
AppVerName=Bevel95 {#AppVersion}
AppPublisher=Bevel95
AppPublisherURL=https://github.com/madkmedia/Bevel95
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Bevel95
VersionInfoDescription=Bevel95 Setup
SourceDir={#SourceDir}
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBase}
; For the person's own account only, never as administrator.
PrivilegesRequired=lowest
; Always Bevel95's own folder: %LOCALAPPDATA%\Bevel95 as Bevel95's programs find it (the
; environment's LOCALAPPDATA, else Windows' own folder for it).
DefaultDirName={%LOCALAPPDATA|{localappdata}}\Bevel95
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableWelcomePage=yes
DisableReadyPage=no
DisableFinishedPage=no
; No uninstaller and no entry of Inno's own: Bevel95 keeps its own entry and its own Remove.
Uninstallable=no
CreateUninstallRegKey=no
; Inno closes nothing: Bevel95's --prepare-install does, its own way.
CloseApplications=no
RestartApplications=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Files]
; The art file first, then the bar (Setup's order: an old bar beside a new art file still finds its own,
; renamed aside by --prepare-install, by its fingerprint), the companions last. Never taken away by
; Inno's roll-back of a failed install (uninsneveruninstall): what was put in place stays a fitting pair.
Source: "bevel95.dat"; DestDir: "{app}"; Flags: ignoreversion uninsneveruninstall; BeforeInstall: WaitForFile('bevel95.dat')
Source: "bevel95.exe"; DestDir: "{app}"; Flags: ignoreversion uninsneveruninstall; BeforeInstall: WaitForFile('bevel95.exe')
; A program the person left open keeps its old file (and its old version, which still opens).
Source: "bevel-help.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('bevel-help.exe'); BeforeInstall: WaitForFile('programs\bevel-help.exe')
Source: "folders.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('folders.exe'); BeforeInstall: WaitForFile('programs\folders.exe')
Source: "minefield.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('minefield.exe'); BeforeInstall: WaitForFile('programs\minefield.exe')
Source: "solitaire.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('solitaire.exe'); BeforeInstall: WaitForFile('programs\solitaire.exe')
Source: "calculator.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('calculator.exe'); BeforeInstall: WaitForFile('programs\calculator.exe')
Source: "explorer-web.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('explorer-web.exe'); BeforeInstall: WaitForFile('programs\explorer-web.exe')
Source: "paint.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('paint.exe'); BeforeInstall: WaitForFile('programs\paint.exe')
Source: "notepad.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('notepad.exe'); BeforeInstall: WaitForFile('programs\notepad.exe')
Source: "mail.exe"; DestDir: "{app}\programs"; Flags: ignoreversion uninsneveruninstall; Check: NotLeftOpen('mail.exe'); BeforeInstall: WaitForFile('programs\mail.exe')

[Messages]
; A file that could not be replaced and the install given up: nothing of the person's is lost (the
; settings are not in the list), and every program left old still finds its own pictures
; (bevel95.old.<fingerprint>.dat); running the installer again repairs it.
SetupAborted=Bevel95 was not installed completely.%n%nRun this installer again to repair it. Your settings are kept.

[Code]
const
  { --prepare-install's exit codes (platform/win/src/install.rs: PREPARED and the others) }
  Prepared = 0;
  PreparedBarClosed = 10;
  PrepareCancelled = 1;
  PrepareCannot = 2;

var
  Answer: TArrayOfString;
  WasInstalled: Boolean;
  BarWasClosed: Boolean;
  FinishRan: Boolean;

{ /VERYSILENT: Bevel95 asks nothing (a first install takes the defaults; open programs are left
  open). /SILENT still shows Bevel95's own questions. }
function VerySilent: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/VERYSILENT') = 0 then
      Result := True;
end;

{ A file to be replaced that something holds for a moment (an antivirus scan) is waited for, up to
  3 seconds, before Inno replaces it; still held, Inno's own error follows (Try again, Skip, Cancel). }
procedure WaitForFile(Name: String);
var
  Path: String;
  I: Integer;
  Stream: TFileStream;
  Free: Boolean;
begin
  Path := ExpandConstant('{app}\' + Name);
  if not FileExists(Path) then
    Exit;
  for I := 1 to 12 do
  begin
    Free := True;
    try
      Stream := TFileStream.Create(Path, fmOpenReadWrite or fmShareExclusive);
      Stream.Free;
    except
      Free := False;
    end;
    if Free then
      Exit;
    Sleep(250);
  end;
  Log('still held after 3 seconds: ' + Name);
end;

function NotLeftOpen(FileName: String): Boolean;
var
  I: Integer;
begin
  Result := True;
  for I := 0 to GetArrayLength(Answer) - 1 do
    if CompareText(Trim(Answer[I]), 'left ' + FileName) = 0 then
      Result := False;
end;

{ The words of --prepare-install's answer file ("say" lines), one paragraph a line. }
function Said: String;
var
  I: Integer;
  Line: String;
begin
  Result := '';
  for I := 0 to GetArrayLength(Answer) - 1 do
  begin
    Line := Answer[I];
    if (Copy(Line, 1, 4) = 'say ') or (Line = 'say') then
    begin
      if Result <> '' then
        Result := Result + #13#10;
      Result := Result + Copy(Line, 5, Length(Line));
    end;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Bar, AnswerFile, Params: String;
  Code: Integer;
begin
  Result := '';
  SetArrayLength(Answer, 0);
  BarWasClosed := False;
  WasInstalled := FileExists(ExpandConstant('{app}\bevel95.exe'));
  ExtractTemporaryFile('bevel95.exe');
  ExtractTemporaryFile('bevel95.dat');
  Bar := ExpandConstant('{tmp}\bevel95.exe');
  AnswerFile := ExpandConstant('{tmp}\prepare-answer.txt');
  DeleteFile(AnswerFile);
  Params := '--prepare-install "' + ExpandConstant('{app}') + '" "' + AnswerFile + '"';
  if VerySilent then
    Params := Params + ' --silent';
  if not Exec(Bar, Params, ExpandConstant('{tmp}'), SW_SHOWNORMAL, ewWaitUntilTerminated, Code) then
  begin
    Result := 'Bevel95 could not prepare the installation (' + SysErrorMessage(Code) + '). Nothing was changed.';
    Exit;
  end;
  if FileExists(AnswerFile) then
    LoadStringsFromFile(AnswerFile, Answer);
  case Code of
    Prepared: ;
    PreparedBarClosed: BarWasClosed := True;
    PrepareCancelled, PrepareCannot:
      begin
        Result := Said;
        if Result = '' then
          Result := 'Bevel95 cannot be installed just now. Nothing was changed.';
      end;
  else
    Result := 'Bevel95 could not prepare the installation (it ended with code ' + IntToStr(Code) + '). Nothing was changed.';
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Params: String;
  Code: Integer;
begin
  if CurStep <> ssPostInstall then
    Exit;
  if WasInstalled then
    Params := '--finish-install update'
  else
    Params := '--finish-install first';
  if VerySilent then
    Params := Params + ' --silent';
  if BarWasClosed then
    Params := Params + ' --bar-was-running';
  if Exec(ExpandConstant('{app}\bevel95.exe'), Params, ExpandConstant('{app}'), SW_SHOWNORMAL, ewWaitUntilTerminated, Code) then
  begin
    { Bevel95 said what failed, if anything did. }
    FinishRan := True;
    if Code <> 0 then
      Log('bevel95.exe --finish-install ended with code ' + IntToStr(Code));
  end
  else
    SuppressibleMsgBox('Bevel95''s files were installed, but its last step could not be run (' + SysErrorMessage(Code) + ').' + #13#10#13#10 + 'Run this installer again to finish it.', mbError, MB_OK, IDOK);
end;

{ The bar was closed for the install, which then did not get as far as --finish-install (it was
  cancelled or failed while copying): the installed bar is started again, through Explorer as the
  desktop shortcut starts it (directly in Bevel95's test mode, so that its scratch place is kept). }
procedure DeinitializeSetup;
var
  Code: Integer;
begin
  if BarWasClosed and not FinishRan then
  begin
    if GetEnv('BEVEL95_SETUP_TEST') <> '' then
      Exec(ExpandConstant('{app}\bevel95.exe'), '', ExpandConstant('{app}'), SW_SHOWNORMAL, ewNoWait, Code)
    else
      Exec(ExpandConstant('{win}\explorer.exe'), '"' + ExpandConstant('{app}\bevel95.exe') + '"', '', SW_SHOWNORMAL, ewNoWait, Code);
  end;
end;
