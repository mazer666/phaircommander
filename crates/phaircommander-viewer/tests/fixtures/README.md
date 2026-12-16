# The pictures of the test

WHAT: the six pictures that the test `image_formats` opens — one file per
      format: PNG, JPEG, GIF, BMP, WebP and TIFF.
WHY: a test that opens no file proves nothing. The pictures carry the size
     seven by five, so the test can check that the viewer reads the size of
     the file and not the name of the file.
HOW: the pictures were written by Pillow (the version 12.2.0) from a plain
     rectangle of seven by five pixels. They are committed with the
     repository, so the test needs no tool of its own and always sees the
     same bytes.

| File | Format |
|---|---|
| `sample.png` | PNG |
| `sample.jpg` | JPEG |
| `sample.gif` | GIF |
| `sample.bmp` | BMP |
| `sample.webp` | WebP |
| `sample.tiff` | TIFF |
