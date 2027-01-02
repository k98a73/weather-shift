use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::ValidateEmail;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Organizer,
    Participant,
}

#[derive(Clone, Copy)]
pub struct UserId(pub Uuid);

pub struct User {
    pub id: UserId,
    pub name: Name,
    pub email: Email,
    pub role: Role,
}

/// 検証ルールに反した値。中身は API の利用者に返す説明。
#[derive(Debug)]
pub struct InvalidValue(pub &'static str);

pub struct Name(String);

impl Name {
    pub fn parse(value: &str) -> Result<Self, InvalidValue> {
        let name = value.trim();
        // NUL は PostgreSQL の text に保存できない。
        if !(1..=100).contains(&name.chars().count()) || name.contains('\0') {
            return Err(InvalidValue(
                "name は前後の空白を除いて1〜100文字で指定してください。",
            ));
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 小文字に揃えたメールアドレス。
pub struct Email(String);

impl Email {
    pub fn parse(value: &str) -> Result<Self, InvalidValue> {
        let email = value.to_lowercase();
        if email.chars().count() > 254 || !email.validate_email() {
            return Err(InvalidValue(
                "email は254文字以内のメールアドレスで指定してください。",
            ));
        }
        Ok(Self(email))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 平文のパスワード。ログに出せないように `Debug` を実装しない。
pub struct Password(String);

impl Password {
    pub fn parse(value: String) -> Result<Self, InvalidValue> {
        if !(15..=128).contains(&value.chars().count()) {
            return Err(InvalidValue("password は15〜128文字で指定してください。"));
        }
        Ok(Self(value))
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_is_trimmed_to_1_to_100_characters() {
        assert_eq!(
            Name::parse("\u{3000} 山田 太郎 \n").unwrap().as_str(),
            "山田 太郎"
        );
        assert!(Name::parse(&format!(" {} ", "あ".repeat(100))).is_ok());
        for invalid in [
            String::new(),
            " \u{3000}".to_owned(),
            "あ".repeat(101),
            "a\0b".to_owned(),
        ] {
            assert!(Name::parse(&invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn email_is_lowercased() {
        assert_eq!(
            Email::parse("Taro.Yamada@Example.COM").unwrap().as_str(),
            "taro.yamada@example.com"
        );
    }

    #[test]
    fn email_has_at_most_254_characters() {
        let of_length = |length: usize| {
            let domain = [
                "b".repeat(63),
                "c".repeat(63),
                "d".repeat(length - 64 - 1 - 128),
            ];
            format!("{}@{}", "a".repeat(64), domain.join("."))
        };
        assert_eq!(of_length(254).len(), 254);
        assert!(Email::parse(&of_length(254)).is_ok());
        assert!(Email::parse(&of_length(255)).is_err());
    }

    #[test]
    fn email_must_be_well_formed() {
        for invalid in [
            "",
            "taro",
            "@example.com",
            "taro@",
            "a b@example.com",
            " taro@example.com",
            "taro@example.com\0",
        ] {
            assert!(Email::parse(invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn password_has_15_to_128_characters() {
        for (length, valid) in [(14, false), (15, true), (128, true), (129, false)] {
            assert_eq!(
                Password::parse("あ".repeat(length)).is_ok(),
                valid,
                "{length}"
            );
        }
    }
}
