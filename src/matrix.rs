//! Two-dimensional codes: QR code (the `qrcode` crate), PDF417 and Data Matrix (the `rxing` crate,
//! a port of ZXing). All three return a grid of modules without a quiet zone.

use crate::encode::{Encoded, length};
use crate::error::{Error, Result};
use crate::options::{EccLevel, Symbology};

pub(crate) fn encode(symbology: Symbology, data: &str, ecc: EccLevel) -> Result<Encoded> {
    if data.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    match symbology {
        Symbology::QrCode => qr(data, ecc),
        Symbology::Pdf417 => pdf417(data),
        _ => data_matrix(data),
    }
}

#[cfg(feature = "qrcode")]
fn qr(data: &str, ecc: EccLevel) -> Result<Encoded> {
    use qrcode::{Color, EcLevel, QrCode};

    let level = match ecc {
        EccLevel::L => EcLevel::L,
        EccLevel::M => EcLevel::M,
        EccLevel::Q => EcLevel::Q,
        EccLevel::H => EcLevel::H,
    };
    let code = QrCode::with_error_correction_level(data.as_bytes(), level)
        .map_err(|error| Error::Encode(format!("QR code: {error}")))?;
    let columns = code.width();
    let modules = code.to_colors().into_iter().map(|color| color == Color::Dark).collect();

    Ok(Encoded::matrix(modules, columns, data.to_owned()))
}

#[cfg(not(feature = "qrcode"))]
fn qr(_data: &str, _ecc: EccLevel) -> Result<Encoded> {
    Err(Error::FeatureDisabled {
        symbology: Symbology::QrCode,
        feature: "qrcode",
    })
}

#[cfg(feature = "pdf417")]
fn pdf417(data: &str) -> Result<Encoded> {
    use rxing::{BarcodeFormat, EncodeHintValue, EncodeHints, Writer, pdf417::PDF417Writer};

    let hints = EncodeHints::default().with(EncodeHintValue::Margin("0".into()));
    let grid = PDF417Writer
        .encode_with_hints(data, &BarcodeFormat::PDF_417, 0, 0, &hints)
        .map_err(|error| Error::Encode(format!("PDF417: {error}")))?;

    Ok(from_bit_matrix(&grid, data))
}

#[cfg(not(feature = "pdf417"))]
fn pdf417(_data: &str) -> Result<Encoded> {
    Err(Error::FeatureDisabled {
        symbology: Symbology::Pdf417,
        feature: "pdf417",
    })
}

#[cfg(feature = "datamatrix")]
fn data_matrix(data: &str) -> Result<Encoded> {
    use rxing::{BarcodeFormat, EncodeHintValue, EncodeHints, Writer, datamatrix::DataMatrixWriter};

    let hints = EncodeHints::default().with(EncodeHintValue::Margin("0".into()));
    let grid = DataMatrixWriter
        .encode_with_hints(data, &BarcodeFormat::DATA_MATRIX, 0, 0, &hints)
        .map_err(|error| Error::Encode(format!("Data Matrix: {error}")))?;

    Ok(from_bit_matrix(&grid, data))
}

#[cfg(not(feature = "datamatrix"))]
fn data_matrix(_data: &str) -> Result<Encoded> {
    Err(Error::FeatureDisabled {
        symbology: Symbology::DataMatrix,
        feature: "datamatrix",
    })
}

#[cfg(any(feature = "pdf417", feature = "datamatrix"))]
fn from_bit_matrix(grid: &rxing::common::BitMatrix, data: &str) -> Encoded {
    let (width, height) = (grid.getWidth(), grid.getHeight());
    let mut modules = Vec::with_capacity(width as usize * height as usize);

    for y in 0..height {
        for x in 0..width {
            modules.push(grid.get(x, y));
        }
    }

    Encoded::matrix(modules, width as usize, data.to_owned())
}
