use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use errors::AppError;
use rustls::pki_types::{
    CertificateDer, PrivateKeyDer, PrivatePkcs1KeyDer, PrivatePkcs8KeyDer, PrivateSec1KeyDer,
};

/// Minimal PEM reader for certificate chains and private keys.
///
/// rustls accepts DER, so this type only strips the armor, decodes the base64 payload and keeps
/// the key encoding the PEM label declares.
pub(crate) struct PemBundle {
    certificates: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
}

impl PemBundle {
    /// Reads a certificate chain and private key from disk.
    pub(crate) fn load(cert_path: &Path, key_path: &Path) -> Result<Self, AppError> {
        let cert_pem = std::fs::read(cert_path).map_err(|error| {
            AppError::Configuration(format!("{}: {error}", cert_path.display()))
        })?;
        let key_pem = std::fs::read(key_path)
            .map_err(|error| AppError::Configuration(format!("{}: {error}", key_path.display())))?;

        let certificates = Self::blocks(&cert_pem, "CERTIFICATE")?
            .into_iter()
            .map(CertificateDer::from)
            .collect::<Vec<_>>();
        if certificates.is_empty() {
            return Err(AppError::Configuration(format!(
                "{}: no CERTIFICATE blocks",
                cert_path.display()
            )));
        }

        let private_key =
            if let Some(der) = Self::blocks(&key_pem, "PRIVATE KEY")?.into_iter().next() {
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(der))
            } else if let Some(der) = Self::blocks(&key_pem, "RSA PRIVATE KEY")?
                .into_iter()
                .next()
            {
                PrivateKeyDer::Pkcs1(PrivatePkcs1KeyDer::from(der))
            } else if let Some(der) = Self::blocks(&key_pem, "EC PRIVATE KEY")?.into_iter().next() {
                PrivateKeyDer::Sec1(PrivateSec1KeyDer::from(der))
            } else {
                return Err(AppError::Configuration(format!(
                    "{}: no PRIVATE KEY block",
                    key_path.display()
                )));
            };

        Ok(Self {
            certificates,
            private_key,
        })
    }

    /// Certificate chain in DER form.
    pub(crate) fn certificates(&self) -> &[CertificateDer<'static>] {
        &self.certificates
    }

    /// Private key in DER form.
    pub(crate) fn private_key(&self) -> &PrivateKeyDer<'static> {
        &self.private_key
    }

    /// Extracts and decodes every PEM block carrying `label`.
    fn blocks(data: &[u8], label: &str) -> Result<Vec<Vec<u8>>, AppError> {
        let text = std::str::from_utf8(data)
            .map_err(|error| AppError::Configuration(format!("invalid PEM text: {error}")))?;
        let begin = format!("-----BEGIN {label}-----");
        let end = format!("-----END {label}-----");
        let mut remaining = text;
        let mut blocks = Vec::new();

        while let Some(start) = remaining.find(&begin) {
            let after_begin = &remaining[start + begin.len()..];
            let Some(end_offset) = after_begin.find(&end) else {
                return Err(AppError::Configuration(format!(
                    "unterminated {label} PEM block"
                )));
            };
            let payload = after_begin[..end_offset]
                .lines()
                .map(str::trim)
                .collect::<String>();
            let der = STANDARD.decode(payload).map_err(|error| {
                AppError::Configuration(format!("invalid {label} base64: {error}"))
            })?;
            blocks.push(der);
            remaining = &after_begin[end_offset + end.len()..];
        }

        Ok(blocks)
    }
}
