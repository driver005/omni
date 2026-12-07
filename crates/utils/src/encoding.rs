use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// Base64 (standard alphabet) encoding helper.
#[derive(Debug, Default, Clone, Copy)]
pub struct Base64Codec;

impl Base64Codec {
    /// Encodes bytes as standard base64.
    #[must_use]
    pub fn encode(&self, bytes: &[u8]) -> String {
        STANDARD.encode(bytes)
    }

    /// Decodes standard base64, returning a message on malformed input.
    pub fn decode(&self, text: &str) -> Result<Vec<u8>, String> {
        STANDARD.decode(text).map_err(|error| error.to_string())
    }
}

/// Lowercase hex encoding helper.
#[derive(Debug, Default, Clone, Copy)]
pub struct HexCodec;

impl HexCodec {
    /// Encodes bytes as lowercase hex.
    #[must_use]
    pub fn encode(&self, bytes: &[u8]) -> String {
        hex::encode(bytes)
    }

    /// Decodes lowercase or uppercase hex.
    pub fn decode(&self, text: &str) -> Result<Vec<u8>, String> {
        hex::decode(text).map_err(|error| error.to_string())
    }
}
