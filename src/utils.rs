use time::{Duration, OffsetDateTime};

pub mod hashing {

    use argon2::{
        Argon2, Params, PasswordVerifier,
        password_hash::{Error, PasswordHash, PasswordHasher, SaltString, rand_core::OsRng},
    };

    pub fn hash_user_password(password: &[u8]) -> Result<String, Error> {
        // Argon2 with custom params (Argon2id v19)
        let argon2 = Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            Params::DEFAULT,
        );

        // Hash password to PHC string ($argon2id$v=19$...)
        let password_hash = argon2
            .hash_password(password, &SaltString::generate(&mut OsRng))?
            .to_string();

        Ok(password_hash)
    }

    pub fn verify_user_password(password: &[u8], hashed_password: &str) -> Result<(), Error> {
        //
        let parsed_hash = PasswordHash::new(hashed_password)?;

        // Argon2 with custom params (Argon2id v19)
        Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            Params::DEFAULT,
        )
        .verify_password(password, &parsed_hash)
    }
}

#[inline]
pub fn token_expiration_in_minutes(minutes: u16) -> i64 {
    OffsetDateTime::now_utc()
        .saturating_add(Duration::minutes(minutes.into()))
        .unix_timestamp()
}

#[inline]
pub fn token_expiration_in_hours(hours: u16) -> i64 {
    OffsetDateTime::now_utc()
        .saturating_add(Duration::hours(hours.into()))
        .unix_timestamp()
}

#[inline]
pub fn token_expiration_in_days(days: u16) -> i64 {
    OffsetDateTime::now_utc()
        .saturating_add(Duration::days(days.into()))
        .unix_timestamp()
}
