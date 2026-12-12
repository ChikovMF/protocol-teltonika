#[derive(Debug)]
#[expect(dead_code, reason = "Fields used only by derived Debug")]
pub(crate) struct UnexpectedEof {
    pub offset: usize,
    pub requested: usize,
    pub remaining_bytes: usize,
}

pub(super) struct Reader<'a> {
    payload: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(payload: &'a [u8]) -> Self {
        Self { payload, offset: 0 }
    }

    pub(super) fn offset(&self) -> usize {
        self.offset
    }

    pub(super) fn remaining(&self) -> usize {
        self.payload.len() - self.offset
    }

    pub(super) fn read_u8(&mut self) -> Result<u8, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<u8>())?;
        Ok(u8::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_u16(&mut self) -> Result<u16, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<u16>())?;
        Ok(u16::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_i16(&mut self) -> Result<i16, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<i16>())?;
        Ok(i16::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_u32(&mut self) -> Result<u32, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<u32>())?;
        Ok(u32::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_i32(&mut self) -> Result<i32, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<i32>())?;
        Ok(i32::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_u64(&mut self) -> Result<u64, UnexpectedEof> {
        let bytes = self.read_bytes(size_of::<u64>())?;
        Ok(u64::from_be_bytes(bytes.try_into().unwrap()))
    }

    pub(super) fn read_bytes(&mut self, length: usize) -> Result<&[u8], UnexpectedEof> {
        let bytes = self
            .payload
            .get(self.offset..self.offset + length)
            .ok_or_else(|| UnexpectedEof {
                offset: self.offset,
                requested: length,
                remaining_bytes: self.remaining(),
            })?;
        self.offset += length;

        Ok(bytes)
    }
}
