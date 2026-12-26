pub(super) enum Slots<'a> {
    Range(std::ops::Range<usize>),
    Slice(&'static [usize]),
    Mod(&'a [usize]),
}

impl Slots<'_> {
    #[inline]
    fn len(&self) -> usize {
        match self {
            Slots::Range(r) => r.len(),
            Slots::Slice(s) => s.len(),
            Slots::Mod(s) => s.len(),
        }
    }
}

impl Iterator for Slots<'_> {
    type Item = usize;
    #[inline]
    fn next(&mut self) -> Option<usize> {
        match self {
            Slots::Range(r) => r.next(),
            Slots::Slice(s) => {
                let (&first, rest) = s.split_first()?;
                *s = rest;
                Some(first)
            },
            Slots::Mod(s) => {
                let (&first, rest) = s.split_first()?;
                *s = rest;
                Some(first)
            },
        }
    }
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}
impl ExactSizeIterator for Slots<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.len()
    }
}