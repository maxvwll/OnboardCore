//! Contratos independentes do Windows. Cada sessão corresponde a um endpoint anexado.
mod device;
mod driver;
mod profile;
pub use device::*;
pub use driver::*;
pub use profile::*;
