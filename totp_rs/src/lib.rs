use byteorder::{BigEndian, ByteOrder};
use data_encoding::BASE32;
use hmac::{Hmac, Mac};
use rand::{rng, Rng};
use sha1::Sha1;
use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

const DIGITS: u32 = 6;
const TIME_STEP_SECONDS: u64 = 30;
const SECRET_LEN_BYTES: usize = 20;

pub struct TOTP {
    #[allow(dead_code)]
    digits: u32,
    #[allow(dead_code)]
    time_step_seconds: u64,
}

impl TOTP {
    pub fn new() -> Self {
        TOTP {
            digits: DIGITS,
            time_step_seconds: TIME_STEP_SECONDS,
        }
    }

    /// Generates a random Base32 encoded secret.
    /// Corresponds to Go's `GenerateSecret`.
    pub fn generate_secret() -> String {
        let mut secret_bytes = vec![0u8; SECRET_LEN_BYTES];
        rng().fill(&mut secret_bytes[..]);
        BASE32.encode(&secret_bytes)
    }

    /// Generates an HOTP (HMAC-Based One-Time Password) code.
    /// This revised version ensures precise byte handling for the counter in HMAC.
    /// Corresponds to Go's `GenerateHOTP`.
    pub fn generate_hotp00(&self, secret: &[u8], counter: u64) -> String {
        // Prepare the counter as an 8-byte big-endian slice.
        // This is the most common and robust way to feed the counter to HMAC.
        let mut buf = [0u8; 8];
        BigEndian::write_u64(&mut buf, counter);

        // Calculate HMAC-SHA1
        // The `Hmac<Sha1>` type aliases to `hmac::Hmac<sha1::Sha1>`.
        let mut mac = Hmac::<Sha1>::new_from_slice(secret)
            .expect("HMAC can be initialized with any key size"); // This should not fail
        mac.update(&buf);
        let hash = mac.finalize().into_bytes(); // The hash is a 20-byte array for SHA1

        // Dynamic Truncation (RFC 4226, Section 5.4)
        let offset = (hash[hash.len() - 1] & 0x0F) as usize; // Get the last 4 bits of the last byte for the offset

        // Extract 4 bytes from the hash, starting at the calculated offset
        // Use `BigEndian::read_u32` for direct conversion
        let truncated_hash = BigEndian::read_u32(&hash[offset..offset + 4]);

        // Clear the most significant bit (MSB) to ensure the result is positive,
        // as per RFC 4226. This also ensures it fits in 31 bits.
        let code = truncated_hash & 0x7FFFFFFF;

        // Calculate the modulus (10^digits).
        let modulus = 10u32.pow(DIGITS);

        // Apply modulus and format the code with leading zeros
        let mut result = String::new();
        write!(
            &mut result,
            "{:0width$}",
            code % modulus,
            width = DIGITS as usize
        )
        .expect("Failed to format string");
        result
    }

    // This is the correct version you should use
    pub fn generate_hotp(&self, secret: &[u8], counter: u64) -> String {
        // Prepare the counter as an 8-byte big-endian slice.
        let mut buf = [0u8; 8];
        BigEndian::write_u64(&mut buf, counter);

        // Calculate HMAC-SHA1
        let mut mac = Hmac::<Sha1>::new_from_slice(secret)
            .expect("HMAC can be initialized with any key size");
        mac.update(&buf);
        let hash = mac.finalize().into_bytes();

        // Dynamic Truncation (RFC 4226, Section 5.4)
        let offset = (hash[hash.len() - 1] & 0x0F) as usize;

        // Extract 4 bytes from the hash
        let truncated_hash = BigEndian::read_u32(&hash[offset..offset + 4]);

        // Clear the most significant bit and apply modulus
        let code = truncated_hash & 0x7FFFFFFF;
        let modulus = 10u32.pow(DIGITS);

        // Format the code with leading zeros
        format!("{:0width$}", code % modulus, width = DIGITS as usize)
    }

    /// Generates a TOTP (Time-Based One-Time Password) code.
    /// Corresponds to Go's `GenerateTOTP`.
    pub fn generate_totp(&self, secret: &str) -> Result<String, String> {
        let secret_bytes = BASE32
            .decode(secret.as_bytes())
            .map_err(|e| e.to_string())?;
        let current_unix_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("SystemTime Error: {}", e))?
            .as_secs();

        let counter = current_unix_time / TIME_STEP_SECONDS;
        Ok(self.generate_hotp(&secret_bytes, counter))
    }

    /// Validates an HOTP code.
    pub fn validate_hotp(&self, secret_bytes: &[u8], counter: u64, code: &str) -> bool {
        let expected = self.generate_hotp(secret_bytes, counter);
        expected == code
    }

    /// Validates a TOTP code within a time window.
    pub fn validate_totp(&self, secret: &str, code: &str) -> Result<bool, String> {
        let secret_bytes = BASE32
            .decode(secret.as_bytes())
            .map_err(|e| e.to_string())?;
        let current_unix_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("SystemTime Error: {}", e))?
            .as_secs();

        let counter = current_unix_time / TIME_STEP_SECONDS;

        // Check current and adjacent time steps (window of -1, 0, +1)
        for i in -1..=1 {
            if let Some(adjusted_counter) = counter.checked_add_signed(i as i64) {
                if self.validate_hotp(&secret_bytes, adjusted_counter, code) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    // Import the necessary items from the parent module.
    use super::*;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_otp_flow() -> Result<(), String> {
        // Create a new TOTP instance.
        let totp = TOTP::new();

        // Generate a new secret using the static method.
        let secret_base32 = TOTP::generate_secret();

        // Generate a TOTP code using the instance method.
        let totp_code = totp.generate_totp(&secret_base32)?;
        assert_eq!(
            totp_code.len(),
            totp.digits as usize,
            "TOTP code should have exactly {} digits",
            totp.digits
        );

        // Validate the generated code immediately.
        let is_valid = totp.validate_totp(&secret_base32, &totp_code)?;
        assert!(
            is_valid,
            "The generated TOTP code should be valid immediately after creation."
        );

        // Test with an intentionally wrong code.
        let wrong_code = if totp_code == "123456" {
            "654321"
        } else {
            "123456"
        };
        let is_valid_wrong = totp.validate_totp(&secret_base32, wrong_code)?;
        assert!(
            !is_valid_wrong,
            "An intentionally wrong code should not be valid."
        );

        Ok(())
    }

    #[test]
    fn test_otp_expiration() -> Result<(), String> {
        // Create a new TOTP instance.
        let totp = TOTP::new();

        // Generate a new secret and a code.
        let secret_base32 = TOTP::generate_secret();
        let totp_code = totp.generate_totp(&secret_base32)?;
        assert_eq!(totp_code.len(), totp.digits as usize);

        // Wait for the code to expire.
        let expiry_test_duration = (totp.time_step_seconds as u64 * 2) + 1;
        sleep(Duration::from_secs(expiry_test_duration));

        // Attempt to validate the original code after it has expired.
        let is_expired_valid = totp.validate_totp(&secret_base32, &totp_code)?;
        assert!(
            !is_expired_valid,
            "The TOTP code should have expired and should not be valid."
        );

        Ok(())
    }

    #[test]
    fn test_output_always_six_digits() -> Result<(), String> {
        // Create a new TOTP instance.
        let totp = TOTP::new();

        // We will generate a large number of TOTP codes to increase the probability
        // of hitting a case where the code value is less than 100,000.
        let num_iterations = 1000;
        let secret_base32 = TOTP::generate_secret();
        let secret_bytes = BASE32.decode(secret_base32.as_bytes()).unwrap();

        for i in 0..num_iterations {
            // Directly test generate_hotp with a counter.
            let hotp_code = totp.generate_hotp(&secret_bytes, i);
            assert_eq!(
                hotp_code.len(),
                totp.digits as usize,
                "HOTP code at counter {} was not {} digits: {}",
                i,
                totp.digits,
                hotp_code
            );
        }

        Ok(())
    }

    #[test]
    fn test_hotp_counter_rollover() -> Result<(), String> {
        // Create a new TOTP instance.
        let totp = TOTP::new();

        let secret_base32 = TOTP::generate_secret();
        let secret_bytes = BASE32.decode(secret_base32.as_bytes()).unwrap();

        let counter_a = u64::MAX - 2;
        let code_a = totp.generate_hotp(&secret_bytes, counter_a);
        assert!(
            totp.validate_hotp(&secret_bytes, counter_a, &code_a),
            "HOTP validation failed for high counter value."
        );

        let counter_b = u64::MAX - 1;
        let code_b = totp.generate_hotp(&secret_bytes, counter_b);
        assert!(
            totp.validate_hotp(&secret_bytes, counter_b, &code_b),
            "HOTP validation failed for a different high counter value."
        );

        Ok(())
    }

    #[test]
    fn test_invalid_base32_secret() {
        // Create a new TOTP instance.
        let totp = TOTP::new();

        let invalid_secret = "JBSWY3DPEHPK3PXPZZZA";
        let result = totp.generate_totp(invalid_secret);
        assert!(
            result.is_err(),
            "generate_totp should return an error for an invalid Base32 secret."
        );

        // Assert that the error message contains the expected string.
        assert!(
            result.unwrap_err().contains("invalid length"),
            "Incorrect error message for invalid Base32 secret."
        );
    }
}
