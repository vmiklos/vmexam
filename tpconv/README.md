# tpconv

Inspired by <http://www.unitconversion.org/unit_converter/typography.html>.

Additional features:

- supports the collabora office UNO API's mm100
- supports OOXML's EMU
- supports device pixels, useful when e.g. measuring distance with kruler inside okular for PDF file
  at 100% zoom, which doesn't use CSS pixels at a fixed 96 DPI

Example usage:

```
tpconv 2 inches in cm
```
