use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt::Debug;

pub trait Signer: Send + Sync + Debug {
    fn sign(&self, data: &[u8]) -> Vec<u8>;
    fn verify(&self, data: &[u8], signature: &[u8]) -> bool;
}

#[derive(Debug, Clone)]
pub struct DummySigner;

impl Signer for DummySigner {
    fn sign(&self, data: &[u8]) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(b"DUMMY_KEY");
        hasher.update(data);
        hasher.finalize().to_vec()
    }

    fn verify(&self, data: &[u8], signature: &[u8]) -> bool {
        let expected = self.sign(data);
        expected == signature
    }
}

impl Signer for Box<dyn Signer> {
    fn sign(&self, data: &[u8]) -> Vec<u8> {
        (**self).sign(data)
    }
    fn verify(&self, data: &[u8], signature: &[u8]) -> bool {
        (**self).verify(data, signature)
    }
}

use crate::runtime::journal::envelope::EventEnvelope;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalSegment {
    pub segment_id: String,
    pub start_sequence: u64,
    pub end_sequence: u64,
    pub envelopes: Vec<EventEnvelope>,
    pub merkle_root: String,
    pub signature: Vec<u8>,
    pub is_sealed: bool,
}

impl JournalSegment {
    pub fn new(segment_id: String, start_sequence: u64) -> Self {
        Self {
            segment_id,
            start_sequence,
            end_sequence: start_sequence,
            envelopes: Vec::new(),
            merkle_root: String::new(),
            signature: Vec::new(),
            is_sealed: false,
        }
    }

    pub fn append(&mut self, envelope: EventEnvelope) {
        if self.is_sealed {
            panic!("JournalError::SegmentSealed - Cannot append to a sealed segment.");
        }
        self.end_sequence = envelope.sequence_number;
        self.envelopes.push(envelope);
    }

    pub fn seal(&mut self, signer: &dyn Signer) {
        if self.is_sealed {
            return;
        }
        self.merkle_root = self.compute_merkle_root();
        self.signature = signer.sign(self.merkle_root.as_bytes());
        self.is_sealed = true;
    }

    pub fn verify_segment(&self, signer: &dyn Signer) -> bool {
        if !self.is_sealed {
            return false;
        }

        // 1. Verify Root
        if !self.verify_root() {
            return false;
        }

        // 2. Verify Signature
        if !self.verify_signature(signer) {
            return false;
        }

        // 3. Verify Chain (internal envelope sequence and hashes)
        if !self.verify_chain() {
            return false;
        }

        true
    }

    pub fn verify_root(&self) -> bool {
        self.compute_merkle_root() == self.merkle_root
    }

    pub fn verify_signature(&self, signer: &dyn Signer) -> bool {
        signer.verify(self.merkle_root.as_bytes(), &self.signature)
    }

    pub fn verify_chain(&self) -> bool {
        for i in 1..self.envelopes.len() {
            let prev = &self.envelopes[i - 1];
            let curr = &self.envelopes[i];

            if curr.previous_hash != prev.event_hash {
                return false;
            }
            if curr.sequence_number != prev.sequence_number + 1 {
                return false;
            }
        }
        true
    }

    fn compute_merkle_root(&self) -> String {
        if self.envelopes.is_empty() {
            return String::new();
        }

        let mut hashes: Vec<String> = self
            .envelopes
            .iter()
            .map(|e| e.event_hash.clone())
            .collect();

        while hashes.len() > 1 {
            let mut next_level = Vec::new();
            for chunk in hashes.chunks(2) {
                let mut hasher = Sha256::new();
                hasher.update(chunk[0].as_bytes());
                if chunk.len() > 1 {
                    hasher.update(chunk[1].as_bytes());
                } else {
                    hasher.update(chunk[0].as_bytes()); // Duplicate if odd
                }

                let result = hasher.finalize();
                // encode as hex manually to avoid pulling in hex crate if missing
                let hex_str: String = result.iter().map(|b| format!("{:02x}", b)).collect();
                next_level.push(hex_str);
            }
            hashes = next_level;
        }

        hashes.pop().unwrap_or_default()
    }
}
