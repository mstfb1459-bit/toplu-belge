; Toplu Belge kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Toplu Belge"
#define Kimlik "D96C989C-F9D9-581F-84E3-2FA47EE20EFB"
#define Exe "TopluBelge.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/toplu-belge"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "TopluBelge-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.TopluBelge"
#define Veri "{localappdata}\Corseus\TopluBelge"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
