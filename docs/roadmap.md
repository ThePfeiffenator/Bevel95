# What is not built yet

Bevel95 works as a daily taskbar, but much of the five looks is still missing. This is the
short list, grouped; the reasons behind what exists are in [decisions.md](decisions.md). Nothing
here is promised, and an issue is the place to say what matters to you.

## The taskbar and Start menu
- A taskbar on every screen (today one taskbar on the main screen lists the windows of all
  screens, as Windows 98 and 2000 did), the taskbar on the other edges.
- Quick Launch's rest: Show Text, Show Title, large icons, dragging shortcuts onto it, the other
  entries of an icon's menu (Send To, Cut, Copy, Rename).
- Balloon messages in the classic style (today Windows 11 shows them as its own notifications),
  the notification area by keyboard (Win+B).
- Windows 98's menus sliding open; Windows 2000's personalized menus and five of its Start Menu
  settings.
- Programs that ask where the taskbar is get the hidden Windows taskbar's place, so a few may
  put their pop-ups slightly too high.

## The looks
- Windows 98 Second Edition, and the first 1995 release of Windows 95.
- In 16 and 256 Colors a few pictures are still converted by rule instead of drawn as the Windows
  drew them, and Help's pages at 256 colors are not yet dotted as the browser drew them.
- Today's programs' icons are drawn in the old style at True Color (`icon_style`); not yet in the
  notification area, nor at 16 and 256 Colors (there they keep the measured 16-color rule).
- Other languages of Windows than English. Names in Latin, Greek and Cyrillic letters show as
  they are; Chinese, Japanese, Korean, Hebrew, Arabic, Thai and right-to-left text still show
  as "?".

## The icon pack
- Hand-made Windows 98 style icons for popular programs in the classic looks (Google Chrome so far);
  more as they are drawn; Store-style apps by their package name.

## Folder windows and Explorer
- Thumbnails, Choose Columns, Customize this Folder, the other Explorer bars (Search, Favorites,
  History), Find, Send To, Format, Rename in the tree, dragging folders in the tree.
- Tabs (Bevel95's own): dropping on a tab, putting tabs in another order.
- The web view's picture preview; Control Panel, Printers, the Recycle Bin and network places
  open Windows' own windows.

## Windows XP and 7
- Both are offered since 0.1.8. The 7 style is its taskbar and Start menu; its other windows are
  the Windows 2000 look's, and it has no desktop of Bevel95's.
- XP's desktop (since 0.1.9): Bliss as XP showed it (a larger Bliss for larger screens), My
  Documents, My Computer, My Network Places and the Recycle Bin with XP's own pictures and
  shadowed labels; its icons open XP's folder windows. XP's own Display Properties (its Desktop
  tab: (None), Bliss or your own picture, stretched, centred or tiled), and its "Desktop Items"
  window behind Customize Desktop... (the desktop's icons switched off and on, with a Recycle Bin
  box of Bevel95's). Still to come: more XP wallpapers, XP's other Display Properties tabs, XP's
  shortcut arrow and menus.
- XP folder windows (in progress since 2026-11-30): XP's blue frame around every Bevel95 window
  under the XP style, XP's menus, the folder window's toolbar and Address bar, XP's icons, Luna
  scroll bars and Details header, and Bevel95's tabs drawn as XP's tab control are in; My Computer and
  the folders open it under the XP style, with XP's own folder pictures and the blue task pane and its links.
  Above size 1 (upscaled) the frame, buttons, toolbar, scroll bars, tabs, header and task pane are
  drawn from 4x stand-in masters with round corners. XP's views are in: Tiles (the default), Icons,
  List and Details, and My Computer in XP's groups; the Folders tree in XP's dress (Windows
  Explorer); sharp small pictures above size 1, XP's own pictures for the kinds of file and drives,
  and the person's own pictures read at 48 for Tiles. Next Thumbnails.
- XP's controls (2026-12-02): under the XP style every Bevel95 window's buttons, check boxes,
  option buttons, group boxes, edit and list boxes, drop-down buttons and property sheet tabs and
  pages are drawn as XP's Luna theme drew them, on XP's dialog colours, with the hot state under the
  pointer; Calculator shows XP's keys, number box and icon, Solitaire XP's twelve card backs. Still
  to come: XP's own Tahoma letters, the Help viewer's XP dress, larger masters for the controls
  above size 1 (XP's message box icons, Luna scroll bars inside dialogs and XP's grayed lists are in).
- XP: All Programs in XP's own white list (today the 2000 look's cascade), grouped buttons with
  their count (today the 2000 look's scroll arrows on a full bar), the arrow hiding notification
  icons, XP's own speaker, network and battery pictures, the user's name in Franklin Gothic, sharp
  letters above size 1 (today XP's small letters enlarged, blocky), XP's own larger hot pictures
  (the task button, Log Off and Turn Off).
- 7: All Programs and typing in the search box in place (today the 2000 look's cascade and Quick
  Search), the jump lists and window pictures, 7's own speaker, network and battery pictures.
- Under both: Quick Launch (XP); Paint, Notepad, Outlook Express and Internet Explorer (under XP
  only Calculator, Minesweeper and Solitaire are listed so far; under 7 none); under 7 the
  desktop. Paint, Notepad, Outlook Express and Internet Explorer show Windows 98's versions in
  the 95 and 2000 looks too.

## Programs
- Paint (Windows 98's) is being built in steps (decisions.md, "Paint"): the window, the first drawing
  tools and its files (New, Open, Save as 98's 24-bit bitmap), its place in the Start menu, the tools'
  own pointers, zooming, the two Select tools (with the clipboard), the Text tool and the Image menu
  with its dialogs, View Bitmap and Set As Wallpaper are in; wide lines exact come next; then 95's, 2000's and XP's.
- Outlook Express (Windows 98's OE 4, decisions.md, "Outlook Express"): the look first, over a local play
  mailbox behind a `Store` trait; no mail is sent or fetched. Composing plain text is in (the New Message window
  with Notepad's editor, drafts, replies; Send leaves the message in the Outbox), and so is reading in its own
  window. Next: real mail through a bundled command-line mail tool (the owner's plan).
- Notepad (Windows 98's, decisions.md, "Notepad"): one font (Fixedsys), one format (UTF-8, UTF-16 and ANSI read,
  each saved back as it was; what would not come back exactly opened read-only), no size limit in practice,
  Word Wrap, Find, Time/Date, in the Start menu and Quick Search. Next: 2000's and XP's Notepad (Lucida
  Console, Format menu, Replace, Go To, status bar), printing, a Help book. More classic programs: WordPad and
  others. Today there are also Minesweeper, Solitaire and
  the Calculator (with their Help books, whose words are written anew for Bevel95).
- Windows 95's small "Topics Found" window in Help's index.
- Internet Explorer (a first pass is in, 98 and 2000 looks): Favorites, History, printing and
  saving, View Source, the Explorer Bars, the toolbar's Search, Favorites, History, Mail, Print and
  Fullscreen buttons, the lists beside Back and Forward and under the address, the Links band's
  buttons, About Internet Explorer, Internet Explorer 3 for the 95 look, the page drawn in the
  look's big pixels and 256-color dithering, the engine's own services switched off where possible.
  Its program picture, Quick Launch's icon and the classic desktop's Internet icon start it (brief
  125); the desktop's Desktop folder in a folder window does not list that icon yet.

## Staying up to date
- The check for a new version (brief 125) tells; it never downloads or installs. An update from
  the bar itself (download, check the file, run Setup's Update) would be a later step, if wanted.

## Platforms
- Windows 10 is reported to work by one user and has not been tried here; Windows 7 and 8.1 would
  need Rust's Windows 7 target and fallbacks for a few newer Windows calls.
- Linux: the core (every look, every rule) has no Windows in it by design, but the Windows layers
  would need counterparts there.
