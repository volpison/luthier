// SPDX-FileCopyrightText: 2027 Nick Volpison (aka Nelson Volpiano Neto) and contributors
// SPDX-License-Identifier: MIT

//! Turns samples into the bytes of a mono 16-bit WAV file.

/// `samples` run from -1 to 1; anything louder is held at full scale.
pub fn encode(sample_rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_bytes = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes()); // size of the format block
    file.extend_from_slice(&1u16.to_le_bytes()); // uncompressed
    file.extend_from_slice(&1u16.to_le_bytes()); // mono
    file.extend_from_slice(&sample_rate.to_le_bytes());
    file.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // bytes a second
    file.extend_from_slice(&2u16.to_le_bytes()); // bytes a sample
    file.extend_from_slice(&16u16.to_le_bytes()); // bits a sample
    file.extend_from_slice(b"data");
    file.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        file.extend_from_slice(&value.to_le_bytes());
    }
    file
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn writes_a_header_that_matches_the_samples() {
        let file = encode(48_000, &[0.0, 1.0, -2.0]);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(file.len(), 50);
        assert_eq!(u32::from_le_bytes(file[4..8].try_into().unwrap()), 42);
        assert_eq!(u32::from_le_bytes(file[24..28].try_into().unwrap()), 48_000);
        assert_eq!(u32::from_le_bytes(file[40..44].try_into().unwrap()), 6);
        assert_eq!(&file[44..], [0, 0, 0xff, 0x7f, 0x01, 0x80]);
    }
}
