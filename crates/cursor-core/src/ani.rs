//! `.ani`: a RIFF of form `ACON` with a header, the durations, the order and one cursor for each frame.

use crate::image::{Budget, Bytes, check_steps};
use crate::{Error, Frame, Pointer, Result, Step, cur, limits};

/// Calls `each` with the name and the bytes of every chunk. Odd ones carry a byte that is not counted.
fn chunks<'a>(data: &'a [u8], mut each: impl FnMut(&[u8], &'a [u8]) -> Result<()>) -> Result<()> {
    let b = Bytes(data);
    let mut at = 0;
    while at < data.len() {
        let len = b.u32(at + 4)? as usize;
        each(b.slice(at, 4)?, b.slice(at + 8, len)?)?;
        at += 8 + len + (len & 1);
    }
    Ok(())
}

fn numbers(data: &[u8], count: usize) -> Result<Vec<u32>> {
    if data.len() != count * 4 {
        return Err(Error::Invalid("a list with other length than declared"));
    }
    Ok(data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|n| u32::from_le_bytes(*n))
        .collect())
}

pub fn read(data: &[u8]) -> Result<Pointer> {
    read_with(data, &mut Budget::default())
}

pub(crate) fn read_with(data: &[u8], budget: &mut Budget) -> Result<Pointer> {
    let (frames, _, steps) = parse(data, budget, false)?;
    Pointer::animated(frames, steps)
}

/// Its first frame. The others are read and checked as well, but each one is dropped before the next.
pub(crate) fn read_first(data: &[u8]) -> Result<Pointer> {
    let (mut frames, count, steps) = parse(data, &mut Budget::default(), true)?;
    if frames.len() == count {
        return Pointer::animated(frames, steps).map(Pointer::into_first);
    }
    check_steps(count, &steps)?;
    Ok(Pointer::still(frames.swap_remove(0)))
}

/// The frames that are kept, how many there were and the steps.
fn parse(
    data: &[u8],
    budget: &mut Budget,
    only_first: bool,
) -> Result<(Vec<Frame>, usize, Vec<Step>)> {
    if data.len() > limits::FILE {
        return Err(Error::TooLarge("the file"));
    }
    let b = Bytes(data);
    if b.slice(0, 4)? != b"RIFF" || b.slice(8, 4)? != b"ACON" {
        return Err(Error::Invalid("it is not an animated cursor"));
    }
    // Windows ignores what comes after the end that the file declares, and so do we.
    let len = (b.u32(4)? as usize)
        .checked_sub(4)
        .ok_or(Error::Invalid("it ends too soon"))?;
    // Some tools declare the size of the whole file, header included. The chunks still have to fit.
    let len = len.min(data.len().saturating_sub(12));
    let (mut header, mut rate, mut order, mut frames) = (None, None, None, None);

    chunks(b.slice(12, len)?, |id, body| {
        let h = Bytes(body);
        match id {
            b"anih" => {
                let (count, steps) = (h.u32(4)? as usize, h.u32(8)? as usize);
                if header.is_some()
                    || body.len() != 36
                    || !(1..=limits::FRAMES).contains(&count)
                    || !(1..=limits::STEPS).contains(&steps)
                {
                    return Err(Error::Invalid("a wrong animation header"));
                }
                header = Some((count, steps, h.u32(28)?));
            }
            b"rate" => rate = Some(body),
            b"seq " => order = Some(body),
            b"LIST" if body.starts_with(b"fram") => {
                if frames.is_some() {
                    return Err(Error::Invalid("two lists of frames"));
                }
                let (mut found, mut total) = (Vec::new(), 0);
                // A single step may show any of the frames, so then all of them are needed.
                let first = only_first && matches!(header, Some((_, steps, _)) if steps > 1);
                chunks(&body[4..], |id, icon| {
                    if id == b"icon" {
                        if total == limits::FRAMES {
                            return Err(Error::TooLarge("the animation"));
                        }
                        let frame = cur::read_frame(icon, true, budget)?;
                        total += 1;
                        if !first || found.is_empty() {
                            found.push(frame);
                        }
                    }
                    Ok(())
                })?;
                frames = Some((found, total));
            }
            _ => {}
        }
        Ok(())
    })?;
    let ((count, steps, pace), (frames, total)) = header
        .zip(frames)
        .ok_or(Error::Invalid("an animation without header or frames"))?;
    if total != count || order.is_none() && steps != count {
        return Err(Error::Invalid("frames are missing"));
    }
    let rate = rate.map_or_else(|| Ok(vec![pace; steps]), |r| numbers(r, steps))?;
    let order = order.map_or_else(|| Ok((0..steps as u32).collect()), |o| numbers(o, steps))?;
    let steps = order
        .into_iter()
        .zip(rate)
        .map(|(frame, jiffies)| Step {
            frame: frame as usize,
            jiffies,
        })
        .collect();
    Ok((frames, total, steps))
}

pub fn write(pointer: &Pointer) -> Result<Vec<u8>> {
    let mut list = b"fram".to_vec();
    for frame in pointer.frames() {
        chunk(&mut list, b"icon", &cur::write_frame(frame)?);
        if list.len() > limits::FILE {
            return Err(Error::TooLarge("the file"));
        }
    }
    let side = |f: fn(&crate::Image) -> u32| {
        pointer
            .frames()
            .iter()
            .flat_map(|x| x.images())
            .map(f)
            .max()
            .unwrap_or(0)
    };
    let first = pointer.steps().first().map_or(1, |s| s.jiffies.max(1));
    // 3: the frames are icons and there is an order.
    let header = [
        36,
        pointer.frames().len() as u32,
        pointer.steps().len() as u32,
        side(crate::Image::width),
        side(crate::Image::height),
        32,
        1,
        first,
        3,
    ];
    let bytes =
        |v: &mut dyn Iterator<Item = u32>| v.flat_map(u32::to_le_bytes).collect::<Vec<u8>>();
    let mut body = b"ACON".to_vec();
    chunk(&mut body, b"anih", &bytes(&mut header.into_iter()));
    chunk(
        &mut body,
        b"rate",
        &bytes(&mut pointer.steps().iter().map(|s| s.jiffies.max(1))),
    );
    chunk(
        &mut body,
        b"seq ",
        &bytes(&mut pointer.steps().iter().map(|s| s.frame as u32)),
    );
    chunk(&mut body, b"LIST", &list);
    let mut out = Vec::with_capacity(body.len() + 8);
    chunk(&mut out, b"RIFF", &body);
    if out.len() > limits::FILE {
        Err(Error::TooLarge("the file"))
    } else {
        Ok(out)
    }
}

fn chunk(out: &mut Vec<u8>, id: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(id);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}
