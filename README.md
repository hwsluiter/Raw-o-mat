# Modelldateien für Raw-o-mat

Dieser Zweig enthält nur KI-Modelldateien, die Raw-o-mat beim ersten Benutzen einer Funktion herunterlädt.

## malstil/arbitrary-image-stylization-v1-256.onnx

- Funktion: "Malstil nach Vorlage" (Stilübertragung).
- Herkunft: Google Magenta, "Arbitrary Image Stylization v1-256", Version 2, bezogen über TF Hub / Kaggle (`google/arbitrary-image-stylization-v1`, Variante `tensorFlow1/256`).
- Lizenz laut Kaggle-Modellseite: Apache 2.0. Der zugehörige Quelltext (github.com/magenta/magenta) steht ebenfalls unter Apache 2.0.
- Umwandlung: unverändertes SavedModel mit `python -m tf2onnx.convert --saved-model <Ordner> --output style.onnx --opset 17`.
- Eingänge: `placeholder` (Foto, NHWC, float 0..1, beliebige Größe), `placeholder_1` (Stilbild 256x256). Ausgang: `output_0`.
- SHA-256: b2865b216abab079a4c14b658626470750a3a6968187e66416ccb539da6cc874
