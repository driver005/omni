use contracts::PreKeyBundle;

/// Stored prekey material for one published bundle, including one-time-use bookkeeping.
#[derive(Debug)]
pub(crate) struct PublishedPreKey {
    bundle: PreKeyBundle,
    one_time_prekey: Option<String>,
    one_time_consumed: bool,
}

impl PublishedPreKey {
    pub(crate) fn new(bundle: PreKeyBundle) -> Self {
        let one_time_prekey = bundle.one_time_prekey.clone();
        Self {
            bundle,
            one_time_prekey,
            one_time_consumed: false,
        }
    }

    /// Returns the bundle, omitting a one-time prekey that was already consumed.
    pub(crate) fn take_bundle(&self) -> PreKeyBundle {
        let mut bundle = self.bundle.clone();
        if self.one_time_consumed {
            bundle.one_time_prekey = None;
        }
        bundle
    }

    /// Marks the one-time prekey consumed, returning `true` only the first time it exists.
    pub(crate) fn consume_one_time(&mut self) -> bool {
        if self.one_time_consumed || self.one_time_prekey.is_none() {
            return false;
        }
        self.one_time_consumed = true;
        true
    }

    /// Returns whether a one-time prekey is still available.
    pub(crate) fn has_one_time(&self) -> bool {
        self.one_time_prekey.is_some() && !self.one_time_consumed
    }
}

#[cfg(test)]
mod tests {
    use super::PublishedPreKey;
    use contracts::PreKeyBundle;

    fn bundle() -> PreKeyBundle {
        PreKeyBundle {
            key_id: "b".to_owned(),
            identity_key: "identity".to_owned(),
            signed_prekey: "signed".to_owned(),
            prekey_signature: "signature".to_owned(),
            one_time_prekey: Some("one-time".to_owned()),
        }
    }

    #[test]
    fn consume_is_single_use() {
        let mut entry = PublishedPreKey::new(bundle());
        assert!(entry.has_one_time());
        assert!(entry.consume_one_time());
        assert!(!entry.consume_one_time());
        assert!(!entry.has_one_time());
        assert!(entry.take_bundle().one_time_prekey.is_none());
    }

    #[test]
    fn bundle_without_one_time_cannot_be_consumed() {
        let mut raw = bundle();
        raw.one_time_prekey = None;
        let mut entry = PublishedPreKey::new(raw);
        assert!(!entry.consume_one_time());
        assert!(!entry.has_one_time());
        assert!(entry.take_bundle().one_time_prekey.is_none());
    }
}
