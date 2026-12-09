# Changelog

## 0.1.1

Most of the formats ZConvert listed now really convert, and the app has a new look.

- Converting to PDF works. Every PDF is now made by LibreOffice, which you install yourself. ZConvert finds it on its own, and until it is there PDF is marked in the list with a note on where to get it.
- PDF to TXT now reads the text in the PDF. PDF to DOCX was removed, because it could never work.
- Conversions between DOCX, ODT, HTML, Markdown and EPUB work, because Pandoc is now really included in the app. Before, the build shipped empty placeholder files.
- Camera RAW files come out as colour photos. They used to be a dark grey pattern. NEF, DNG and ARW files are recognised as RAW instead of TIFF.
- AVIF images can be converted to other formats, and HEIC photos of any width convert. Some widths used to fail or come out skewed.
- Portrait photos stay upright after converting.
- Transparent PNG and SVG files get a white background in JPEG and BMP, instead of black. Text inside SVG files is drawn now, and soft SVG edges keep their colour.
- An existing file is never replaced unless you chose Replace. Making a PDF could overwrite a PDF of the same name before, and two files with the same name converting at once could overwrite each other.
- The Files at the same time setting works. All files used to convert at once.
- You can drop more files onto the list. It only worked on the empty screen.
- A folder you pick for a file is kept, also when you pick it before a format, and cancelling the folder picker no longer resets it. A new button saves next to the original again.
- Stop now waits until the files that are converting are finished, so nothing is written after the app says it stopped, and those files still show up in History.
- Remove metadata does what it says in both positions. With it off, camera and location details are kept in JPEG, PNG and WebP files. With it on, author and document properties are also removed from DOCX, ODT, XLSX and PPTX files and from documents converted with Pandoc.
- New conversions: Markdown to DOCX, ODT and PDF, HTML to Markdown, DOCX, ODT and PDF, TXT to HTML, PDF, DOCX and ODT, ODT and EPUB as sources, DOC, PPT, PPTX and Excel files to PDF, and more image pairs such as HEIC to AVIF.
- Photo files in the list show a small preview, also HEIC and RAW files. Before, previews never loaded.
- When a conversion fails, the reason is written under the file. It used to be hidden in a tooltip.
- History is kept after you close the app and can be filtered by name, format or failures. Clear history and Clear list can be undone.
- Settings are saved as you change them, and the Theme setting works. The dark theme never showed before.
- A new look built around type sorts: every format is a small block you set for each file, the empty screen lists everything ZConvert can read, and a line along the bottom bar shows progress. It has its own fonts, a readable light theme, keyboard shortcuts and a visible focus ring.
- The Test Suite page is gone from the app. It was a tool for development.
- Converted files can be read by other users on Linux and macOS. They were saved readable by you only.
- Pandoc runs in its sandbox mode, so it cannot fetch images from the web, and the app has a strict content security policy and fewer permissions.
- The installers have libheif and its HEIC and AVIF decoders built in, so those photos convert without installing anything. macOS 11 or newer is needed.
- Version 0.1.1.
