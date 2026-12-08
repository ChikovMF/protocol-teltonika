use crate::DecodeError;

pub(super) struct Reader<'a> {
    payload: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(payload: &'a [u8]) -> Self {
        Self { payload, offset: 0 }
    }

    pub(super) fn read_u8(&mut self) -> Result<u8, DecodeError> {
        let bytes = self
            .payload
            .get(self.offset..self.offset + 1)
            .ok_or(DecodeError::UnexpectedEof)?;
        self.offset += 1;
        Ok(u8::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self
            .payload
            .get(self.offset..self.offset + 4)
            .ok_or(DecodeError::UnexpectedEof)?;
        self.offset += 4;
        Ok(u32::from_be_bytes(bytes.try_into().unwrap()))
    }
}
