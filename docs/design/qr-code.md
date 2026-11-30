# QR code plugin

The independently versioned `qr.code` WebAssembly connector generates a QR
symbol from private connection settings. The host gives it a settings-only run
configuration with no permitted HTTP origin. Settings changes invalidate the
previous matrix and schedule generation using the existing connector worker.
Preview and display use the cached result. No scan or rendering step contacts
the address encoded in the symbol.

The guest formats the selected payload, escapes Wi-Fi fields and encodes it
with Project Nayuki’s QR encoder at medium or greater error correction. For
non-ASCII text it specifies UTF-8 explicitly. Its single-row `qr` dataset
contains a `matrix` text field with the module count, a colon and base64
row-major bits. A set bit represents a black module. Layouts and saved designs
bind to this field by connection ID. Passwords use the existing redacted secret
setting. The matrix and rendered images are readable by a scanner.

The host validates the matrix dimensions and exact packed length before
drawing. The QR block paints a white square, including a margin of at least four
modules, then fills the black modules at a whole-pixel scale. If the square
cannot fit, the renderer reports overflow and omits the symbol. Normal layout,
rotation, preview and display acknowledgements handle the finished frame.
