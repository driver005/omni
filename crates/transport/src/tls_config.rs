use std::path::{Path, PathBuf};
use std::sync::Arc;

use errors::AppError;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

/// Location of the PEM certificate chain and private key used for TLS.
#[derive(Debug, Clone)]
pub struct TlsConfig {
    cert_path: PathBuf,
    key_path: PathBuf,
}

impl TlsConfig {
    /// Creates a TLS configuration from a certificate chain and private key path.
    #[must_use]
    pub fn new(cert_path: impl AsRef<Path>, key_path: impl AsRef<Path>) -> Self {
        Self {
            cert_path: cert_path.as_ref().to_path_buf(),
            key_path: key_path.as_ref().to_path_buf(),
        }
    }

    /// Path to the PEM certificate chain.
    #[must_use]
    pub fn cert_path(&self) -> &Path {
        &self.cert_path
    }

    /// Path to the PEM private key.
    #[must_use]
    pub fn key_path(&self) -> &Path {
        &self.key_path
    }

    /// Loads the certificate and key into a rustls server configuration.
    ///
    /// ALPN advertises HTTP/2 only, matching the transport requirement that TLS traffic is
    /// HTTP/2.
    pub fn load(&self) -> Result<rustls::ServerConfig, AppError> {
        let certificates = CertificateDer::pem_file_iter(&self.cert_path)
            .map_err(|error| {
                AppError::Configuration(format!("{}: {error}", self.cert_path.display()))
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| {
                AppError::Configuration(format!("{}: {error}", self.cert_path.display()))
            })?;
        if certificates.is_empty() {
            return Err(AppError::Configuration(format!(
                "{}: no CERTIFICATE blocks",
                self.cert_path.display()
            )));
        }
        let private_key = PrivateKeyDer::from_pem_file(&self.key_path).map_err(|error| {
            AppError::Configuration(format!("{}: {error}", self.key_path.display()))
        })?;
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|error| {
                AppError::Configuration(format!("rustls protocol configuration: {error}"))
            })?
            .with_no_client_auth()
            .with_single_cert(certificates, private_key)
            .map_err(|error| {
                AppError::Configuration(format!("invalid TLS certificate or key: {error}"))
            })?;
        config.alpn_protocols = vec![b"h2".to_vec()];
        Ok(config)
    }
}
