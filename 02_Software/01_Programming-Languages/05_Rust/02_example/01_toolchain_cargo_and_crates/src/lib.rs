//! CRC-8 with the polynomial 0x07, start value 0.

/// Checksum of `data`.
///
/// ```
/// assert_eq!(crctool::crc8(b"123456789"), 0xF4);
/// ```
pub fn crc8(data: &[u8]) -> u8 {
    data.iter().fold(0, |crc, byte| step(crc ^ byte))
}

// no `pub`: visible in this module and its children only
fn step(mut crc: u8) -> u8 {
    for _ in 0..8 {
        let carry = crc & 0x80 != 0;
        crc <<= 1;
        if carry {
            crc ^= 0x07;
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_value() {
        assert_eq!(crc8(b"123456789"), 0xF4);
    }

    #[test]
    fn empty_input_gives_start_value() {
        assert_eq!(crc8(&[]), 0);
    }

    #[test]
    fn private_functions_can_be_tested_here() {
        assert_eq!(step(0x01), 0x07); // one bit: the polynomial itself
    }
}
