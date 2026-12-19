use anyhow::{Context, Result};
use keyring::Entry;

pub fn secret_id(project: &str, env: &str, key: &str) -> String {
    format!("ctx:{project}:{env}:{key}")
}

fn entry_for(project: &str, env: &str, key: &str) -> Result<Entry> {
    let service = secret_id(project, env, key);
    Entry::new(&service, key).with_context(|| format!("Failed to access OS Keychain for '{key}'"))
}

pub fn set_secret(project: &str, env: &str, key: &str, value: &str) -> Result<()> {
    let entry = entry_for(project, env, key)?;
    entry
        .set_password(value)
        .with_context(|| format!("Failed to store secret '{key}' in OS Keychain"))?;
    Ok(())
}

pub fn get_secret(project: &str, env: &str, key: &str) -> Result<String> {
    let entry = entry_for(project, env, key)?;
    entry
        .get_password()
        .with_context(|| format!("Failed to retrieve secret '{key}' from OS Keychain"))
}

pub fn delete_secret(project: &str, env: &str, key: &str) -> Result<()> {
    let entry = entry_for(project, env, key)?;
    entry
        .delete_credential()
        .with_context(|| format!("Failed to delete secret '{key}' from OS Keychain"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_id_matches_expected_namespace() {
        assert_eq!(
            secret_id("myapp", "prod", "DB_PASS"),
            "ctx:myapp:prod:DB_PASS"
        );
    }
}
