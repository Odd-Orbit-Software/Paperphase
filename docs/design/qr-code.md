# QR code plugin

The `qr.code` Wasm connector builds a QR symbol from private connection settings. It has its own release version.
The host grants no HTTP access. A settings change invalidates the cached matrix and schedules the connector worker.
Preview and display use the resulting matrix. Rendering the symbol makes no request to the encoded address.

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
