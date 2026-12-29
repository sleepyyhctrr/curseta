use crate::{Error, Result, limits};

/// One drawing at one size: straight RGBA from the top row, and the point that aims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    width: u32,
    height: u32,
    hotspot: (u32, u32),
    pixels: Vec<u8>,
    /// The file inverted what was under it. Here it is only black, so on black it cannot be seen.
    pub inverts: bool,
}

impl Image {
    pub fn new(width: u32, height: u32, hotspot: (u32, u32), pixels: Vec<u8>) -> Result<Self> {
        if !(1..=limits::SIDE).contains(&width) || !(1..=limits::SIDE).contains(&height) {
            return Err(Error::Invalid("sides must be 1 to 256"));
        }
        if hotspot.0 >= width || hotspot.1 >= height {
            return Err(Error::Hotspot {
                x: hotspot.0,
                y: hotspot.1,
                width,
                height,
            });
        }
        if pixels.len() != (width * height * 4) as usize {
            return Err(Error::Invalid("pixels do not fill the image"));
        }
        Ok(Self {
            width,
            height,
            hotspot,
            pixels,
            inverts: false,
        })
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    pub fn hotspot(&self) -> (u32, u32) {
        self.hotspot
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

/// One moment of the animation, at every size that there is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    images: Vec<Image>,
}

impl Frame {
    pub fn new(images: Vec<Image>) -> Result<Self> {
        if images.is_empty() || images.len() > limits::IMAGES {
            return Err(Error::Invalid("a frame needs 1 to 32 images"));
        }
        Ok(Self { images })
    }
    pub fn images(&self) -> &[Image] {
        &self.images
    }

    /// The image to show at a size: the smallest one that covers it or, without any, the largest.
    pub fn best(&self, side: u32) -> Option<&Image> {
        self.images
            .iter()
            .filter(|i| i.width >= side)
            .min_by_key(|i| i.width)
            .or_else(|| self.images.iter().max_by_key(|i| i.width))
    }
}

/// Which frame to show, and for how many sixtieths of a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub frame: usize,
    pub jiffies: u32,
}

/// A whole pointer. A still one has one frame and one step without duration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer {
    frames: Vec<Frame>,
    steps: Vec<Step>,
}

impl Pointer {
    pub fn still(frame: Frame) -> Self {
        Self {
            frames: vec![frame],
            steps: vec![Step {
                frame: 0,
                jiffies: 0,
            }],
        }
    }

    pub fn animated(frames: Vec<Frame>, steps: Vec<Step>) -> Result<Self> {
        check_steps(frames.len(), &steps)?;
        if steps.len() == 1 {
            let frame = steps[0].frame;
            return frames
                .into_iter()
                .nth(frame)
                .map(Self::still)
                .ok_or(Error::Invalid("a step shows a frame that does not exist"));
        }
        Ok(Self { frames, steps })
    }

    pub(crate) fn into_first(mut self) -> Self {
        self.frames.truncate(1);
        self.steps = vec![Step {
            frame: 0,
            jiffies: 0,
        }];
        self
    }

    pub(crate) fn pixel_bytes(&self) -> u64 {
        self.frames
            .iter()
            .flat_map(|frame| frame.images())
            .map(|image| image.pixels().len() as u64)
            .sum()
    }

    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }
    pub fn is_animated(&self) -> bool {
        self.steps.len() > 1
    }

    /// The frame that is seen after some time. The animation goes round.
    pub fn at(&self, milliseconds: u64) -> Option<&Frame> {
        let total: u64 = self.steps.iter().map(|s| u64::from(s.jiffies)).sum();
        let mut left = (milliseconds * 60 / 1000).checked_rem(total).unwrap_or(0);
        for step in &self.steps {
            if left < u64::from(step.jiffies) || total == 0 {
                return self.frames.get(step.frame);
            }
            left -= u64::from(step.jiffies);
        }
        self.frames.first()
    }
}

/// Whether some steps can be shown with so many frames.
pub(crate) fn check_steps(frames: usize, steps: &[Step]) -> Result<()> {
    if !(1..=limits::FRAMES).contains(&frames) || !(1..=limits::STEPS).contains(&steps.len()) {
        return Err(Error::Invalid(
            "an animation needs 1 to 256 frames and 1 to 1024 steps",
        ));
    }
    if steps.iter().any(|s| s.frame >= frames) {
        return Err(Error::Invalid("a step shows a frame that does not exist"));
    }
    // With a single step nothing moves, and its duration does not matter.
    if steps.len() > 1
        && steps
            .iter()
            .any(|s| s.jiffies == 0 || s.jiffies > i32::MAX as u32)
    {
        return Err(Error::Invalid("a step without duration"));
    }
    Ok(())
}

/// Reads numbers without ever going past the end.
pub(crate) struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn slice(&self, start: usize, len: usize) -> Result<&'a [u8]> {
        start
            .checked_add(len)
            .and_then(|end| self.0.get(start..end))
            .ok_or(Error::Invalid("it ends too soon"))
    }
    pub fn u16(&self, at: usize) -> Result<u16> {
        let b = self.slice(at, 2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn u32(&self, at: usize) -> Result<u32> {
        let b = self.slice(at, 4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// How much picture a file may unfold into.
pub(crate) struct Budget {
    pub spent: u64,
    allowance: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self::new(u64::MAX)
    }
}

impl Budget {
    pub fn new(allowance: u64) -> Self {
        Self {
            spent: 0,
            allowance,
        }
    }

    pub fn take(&mut self, width: u32, height: u32) -> Result<()> {
        let spent = self.spent + u64::from(width) * u64::from(height) * 4;
        if spent > self.allowance {
            return Err(Error::TooLarge("the pack pixels"));
        }
        if spent > limits::PIXEL_BYTES {
            return Err(Error::TooLarge("the picture"));
        }
        self.spent = spent;
        Ok(())
    }
}
