//! Native steganography engine. The Python extension exposes byte-oriented APIs;
//! encryption and key management intentionally remain in the application layer.

pub mod algorithms;
pub mod audio;
pub mod decoder;
pub mod encoder;
pub mod error;
pub mod image;
pub mod video;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyModule};

use crate::decoder::extractor;
use crate::encoder::lsb;

/// Embed an opaque payload in an image and return the resulting PNG bytes.
/// The caller should encrypt sensitive payloads before passing them here.
#[pyfunction]
fn encode_lsb<'py>(
    py: Python<'py>,
    image_bytes: &Bound<'py, PyBytes>,
    payload: &Bound<'py, PyBytes>,
) -> PyResult<Bound<'py, PyBytes>> {
    let encoded = lsb::encode(image_bytes.as_bytes(), payload.as_bytes())
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new_bound(py, &encoded))
}

/// Extract and verify the opaque payload from an image containing this format.
#[pyfunction]
fn decode_lsb<'py>(
    py: Python<'py>,
    image_bytes: &Bound<'py, PyBytes>,
) -> PyResult<Bound<'py, PyBytes>> {
    let payload = extractor::decode_lsb(image_bytes.as_bytes())
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new_bound(py, &payload))
}

/// Return the maximum payload size in bytes for an encoded image's dimensions.
#[pyfunction]
fn capacity_bytes(width: u32, height: u32) -> PyResult<usize> {
    algorithms::capacity_bytes(width, height)
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn stego_core(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(encode_lsb, module)?)?;
    module.add_function(wrap_pyfunction!(decode_lsb, module)?)?;
    module.add_function(wrap_pyfunction!(capacity_bytes, module)?)?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
