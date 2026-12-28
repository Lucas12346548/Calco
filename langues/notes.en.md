# Changes

Same versions and same points as CHANGEMENTS.md, in the same order. A test refuses the build if one is missing.

## Version 1.4.0

### ✨ New features
- **English and Spanish** : Calco speaks French, English and Spanish. It follows the Windows language, or you pick one in the settings.
- **Update notes** : after an update, a small window shows what has changed. It appears only once per version.
- **Update history** : every version of Calco can be read in the settings, even without Internet.

### 🔧 Improvements
- **Numbers for each country** : decimal and thousands separators follow your language and your Windows region.
- **Keyboard scrolling** : the arrow keys, Page Up, Page Down, Home and End scroll the panels.
- **Safer pasting** : Calco reads thousands written the French or the English way, and ignores the text around the number.

### 🐛 Bug fixes
- **Copying an impossible calculation** : Calco copied 0. It now shows the error and leaves your clipboard alone.
- **Pasting very large numbers** : 1.5E21 lost its exponent and gave a wrong number.
- **Pasting a currency** : pasting 100 EUR added a square root.
- **Pasting a negative number** : after a result, it was subtracted instead of replacing it.
- **Very small powers** : 10^−400 showed “Number too large”. The result is 0.

## Version 1.3.0

### ✨ New features
- **Custom installer** : designed and written for Calco, it opens and installs in less than a second.
- **Settings** : the button next to the pin, or the S key, sets the theme, animations and updates.
- **Follow Windows** : Calco switches between light and dark with Windows.

### 🔧 Improvements
- **Clearer updates** : what's new and the download progress show up in Calco.
- **History kept** : your calculations stay there during an update.

### ⚡ Performance
- **Less processor use** : Calco only redraws what changes and sleeps the rest of the time.
- **Less private memory** : Calco takes less of it, without forcing Windows to empty it.

### 🎨 Interface
- **Ten new themes** : OLED Black, Pure White, Nord, Sakura, Forest, Ocean, Sunset, Neon Purple, Retro LCD and Coffee.

## Version 1.2.0

### 🔧 Improvements
- **New installer** : it still works without administrator rights.
- **Microsoft tools** : Calco is built with them, and each program has complete identity details.

### 🎨 Interface
- **Eight themes** : Petrol, Night, Cherry, Maquis, Charcoal, Sand, Frost and Lilac. The button is at the top left, or press T.
- **New animations** : the keyboard appearing, a ripple on the clicked key, sliding digits, a wave after the equals sign, a shake on error.
- **Windows setting respected** : if you turn off animations in Windows, Calco turns them off too.

## Version 1.1.0

### ✨ New features
- **First public version** : a lightweight Windows calculator, without Electron or WebView.
- **Live result** : it shows while you type.
- **Complete calculations** : precedence, brackets, percentages, square root, square, power and pi.
- **Exact decimal maths** : 0.1 + 0.2 gives 0.3.
- **History** : the last 50 calculations, reused with one click.
- **Pin** : it keeps Calco above other windows.
- **Full keyboard support** : copy, paste and every calculation.
- **Automatic updates** : a button appears when a new version is ready.
- **One-click installer** : it works without administrator rights.
