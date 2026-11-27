/// Kelvaroq patch 0032, adapted for Neptune's live and snapshot readback queues.
/// (resource, source offset, destination offset, byte count). Only the GPU copy
/// commands are joined; each piece still has its own CPU merge and fence history.
pub(super) fn relay_copy_runs<'a, T: 'a>(
    pieces: impl Iterator<Item = (&'a T, u64, u64, u64)>,
    join: bool,
) -> impl Iterator<Item = (&'a T, u64, u64, u64)> {
    let mut pieces = pieces.peekable();
    std::iter::from_fn(move || {
        let (resource, from, to, mut bytes) = pieces.next()?;
        if join {
            while let Some((_, _, _, more)) = pieces.next_if(|&(next, src, dst, size)| {
                std::ptr::eq(resource, next)
                    && from.checked_add(bytes) == Some(src)
                    && to.checked_add(bytes) == Some(dst)
                    && bytes.checked_add(size).is_some()
            }) {
                bytes += more;
            }
        }
        Some((resource, from, to, bytes))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn joined_readback_preserves_resources_order_and_gaps() {
        let first = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let second = [11u8, 12, 13, 14, 15, 16, 17, 18];
        let pieces = [
            (&first, 0, 0, 2), (&first, 2, 2, 2), (&second, 4, 4, 2),
            (&second, 6, 8, 1), (&second, 0, 9, 2), (&first, 3, 0, 2),
        ];
        for (join, commands) in [(false, 6), (true, 5)] {
            let mut output = [0xff; 11];
            let mut count = 0;
            for (resource, src, dst, size) in super::relay_copy_runs(pieces.into_iter(), join) {
                let (src, dst, size) = (src as usize, dst as usize, size as usize);
                output[dst..dst + size].copy_from_slice(&resource[src..src + size]);
                count += 1;
            }
            assert_eq!(count, commands);
            assert_eq!(output, [4, 5, 3, 4, 15, 16, 0xff, 0xff, 17, 11, 12]);
        }
        for pieces in [
            [(&first, u64::MAX, 0, 1), (&first, 0, 1, 1)],
            [(&first, 0, u64::MAX, 1), (&first, 1, 0, 1)],
        ] {
            assert_eq!(super::relay_copy_runs(pieces.into_iter(), true).count(), 2);
        }
    }
}
