use aes::Aes256;
use aes::cipher::{BlockDecrypt, KeyInit, generic_array::GenericArray};
use byteorder::{ByteOrder, LittleEndian};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone)]
pub enum ReaderError {
    BufferTooSmall { needed: usize, available: usize },
    InvalidUtf8(String),
    InvalidUtf16(String),
    DecryptionFailed(String),
    NoEncryptionKey,
    InvalidPlayerType(u8),
}

impl fmt::Display for ReaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReaderError::BufferTooSmall { needed, available } => {
                write!(f, "Buffer too small: needed {}, available {}", needed, available)
            }
            ReaderError::InvalidUtf8(msg) => write!(f, "Invalid UTF-8: {}", msg),
            ReaderError::InvalidUtf16(msg) => write!(f, "Invalid UTF-16: {}", msg),
            ReaderError::DecryptionFailed(msg) => write!(f, "Decryption failed: {}", msg),
            ReaderError::NoEncryptionKey => write!(f, "No encryption key found"),
            ReaderError::InvalidPlayerType(byte) => write!(f, "Invalid player type: {}", byte),
        }
    }
}

impl std::error::Error for ReaderError {}

#[derive(Serialize, Deserialize, Debug)]
pub struct Reader {
    pub buffer: Vec<u8>,
    pub offset: usize,
    pub encryption_key: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Vec3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Vec4d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Reader {
    pub fn new(buffer: Vec<u8>) -> Self {
        Self {
            buffer,
            offset: 0,
            encryption_key: None,
        }
    }

    pub fn skip(&mut self, byte_count: usize) {
        self.offset += byte_count;
    }

    fn ensure_bytes(&self, count: usize) -> Result<(), ReaderError> {
        if self.offset + count > self.buffer.len() {
            return Err(ReaderError::BufferTooSmall {
                needed: count,
                available: self.buffer.len().saturating_sub(self.offset),
            });
        }
        Ok(())
    }

    pub fn read_u16(&mut self) -> Result<u16, ReaderError> {
        self.ensure_bytes(2)?;
        let num = LittleEndian::read_u16(&self.buffer[self.offset..self.offset + 2]);
        self.skip(2);
        Ok(num)
    }

    pub fn read_u32(&mut self) -> Result<u32, ReaderError> {
        self.ensure_bytes(4)?;
        let num = LittleEndian::read_u32(&self.buffer[self.offset..self.offset + 4]);
        self.skip(4);
        Ok(num)
    }

    pub fn read_u64(&mut self) -> Result<u64, ReaderError> {
        self.ensure_bytes(8)?;
        let num = LittleEndian::read_u64(&self.buffer[self.offset..self.offset + 8]);
        self.skip(8);
        Ok(num)
    }

    pub fn read_i32(&mut self) -> Result<i32, ReaderError> {
        self.ensure_bytes(4)?;
        let num = LittleEndian::read_i32(&self.buffer[self.offset..self.offset + 4]);
        self.skip(4);
        Ok(num)
    }

    pub fn read_f32(&mut self) -> Result<f32, ReaderError> {
        self.ensure_bytes(4)?;
        let num = LittleEndian::read_f32(&self.buffer[self.offset..self.offset + 4]);
        self.skip(4);
        Ok(num)
    }

    pub fn read_f64(&mut self) -> Result<f64, ReaderError> {
        self.ensure_bytes(8)?;
        let num = LittleEndian::read_f64(&self.buffer[self.offset..self.offset + 8]);
        self.skip(8);
        Ok(num)
    }

    pub fn read_byte(&mut self) -> Result<u8, ReaderError> {
        self.ensure_bytes(1)?;
        let byte = self.buffer[self.offset];
        self.skip(1);
        Ok(byte)
    }

    pub fn read_bytes(&mut self, byte_count: usize) -> Result<&[u8], ReaderError> {
        self.ensure_bytes(byte_count)?;
        let bytes = &self.buffer[self.offset..self.offset + byte_count];
        self.offset += byte_count;
        Ok(bytes)
    }

    pub fn read_bool(&mut self) -> Result<bool, ReaderError> {
        Ok(self.read_i32()? == 1)
    }

    pub fn read_id(&mut self) -> Result<String, ReaderError> {
        let bytes = self.read_bytes(16)?;
        Ok(bytes.iter().map(|b| format!("{:02x}", b)).collect())
    }

    pub fn read_string(&mut self) -> Result<String, ReaderError> {
        let string_length = self.read_i32()?;
        match string_length {
            0 => Ok(String::new()),
            n if n < 0 => {
                let mut u16_vec: Vec<u16> = vec![];
                for _ in 0..-string_length {
                    u16_vec.push(self.read_u16()?);
                }
                u16_vec.pop();
                String::from_utf16(&u16_vec)
                    .map_err(|e| ReaderError::InvalidUtf16(e.to_string()))
            }
            _ => {
                let bytes = self.read_bytes(string_length as usize)?.to_vec();
                let mut byte_vec = bytes;
                byte_vec.pop();
                String::from_utf8(byte_vec)
                    .map_err(|e| ReaderError::InvalidUtf8(e.to_string()))
            }
        }
    }

    pub fn read_string_vec(&mut self) -> Result<Vec<String>, ReaderError> {
        let array_length = self.read_u32()?;
        let mut vec = Vec::with_capacity(array_length as usize);
        for _ in 0..array_length {
            vec.push(self.read_string()?);
        }
        Ok(vec)
    }

    pub fn read_string_u32_tuple_vec(&mut self) -> Result<Vec<(String, u32)>, ReaderError> {
        let array_length = self.read_u32()?;
        let mut vec = Vec::with_capacity(array_length as usize);
        for _ in 0..array_length {
            vec.push((self.read_string()?, self.read_u32()?));
        }
        Ok(vec)
    }

    pub fn decrypt_buffer(&self, data: Vec<u8>) -> Result<Self, ReaderError> {
        let raw_key = self.encryption_key.as_ref()
            .ok_or(ReaderError::NoEncryptionKey)?;

        let key = GenericArray::from_slice(raw_key);
        let cipher = Aes256::new(key);
        
        // ECB mode with AES - decrypt in 16-byte blocks
        let mut decrypted = data.clone();
        for chunk in decrypted.chunks_exact_mut(16) {
            let block = GenericArray::from_mut_slice(chunk);
            cipher.decrypt_block(block);
        }
        
        // Remove zero padding
        while decrypted.last() == Some(&0) && !decrypted.is_empty() {
            decrypted.pop();
        }

        Ok(Self {
            offset: 0,
            buffer: decrypted,
            encryption_key: None,
        })
    }
    
    // 3x8byte = 24byte
    #[allow(dead_code)]
    pub fn read_vec_3d(&mut self) -> Result<Vec3d, ReaderError> {
        Ok(Vec3d {
            x: self.read_f64()?,
            y: self.read_f64()?,
            z: self.read_f64()?,
        })
    }
    
    // 4x8byte = 32byte
    #[allow(dead_code)]
    pub fn read_vec_4d(&mut self) -> Result<Vec4d, ReaderError> {
        Ok(Vec4d {
            x: self.read_f64()?,
            y: self.read_f64()?,
            z: self.read_f64()?,
            w: self.read_f64()?,
        })
    }
}
