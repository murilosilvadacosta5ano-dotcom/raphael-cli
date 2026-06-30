const PERSONAL_ACCESS_TOKEN_PREFIX: &str = "at-";

pub(super) enum RaphaelAccessToken<'a> {
    PersonalAccessToken(&'a str),
    AgentIdentityJwt(&'a str),
}

pub(super) fn classify_raphael_access_token(access_token: &str) -> RaphaelAccessToken<'_> {
    if access_token.starts_with(PERSONAL_ACCESS_TOKEN_PREFIX) {
        RaphaelAccessToken::PersonalAccessToken(access_token)
    } else {
        RaphaelAccessToken::AgentIdentityJwt(access_token)
    }
}

#[cfg(test)]
#[path = "access_token_tests.rs"]
mod tests;
