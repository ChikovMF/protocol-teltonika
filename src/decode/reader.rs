pub(super) struct Reader<'a> {
    payload: &'a [u8],
    offset: usize,
}
