pub(crate) fn quote_arg(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub(crate) fn validate_remote_path(path: &str) -> Result<(), String> {
    if !path.starts_with('/') || path.len() > 512 || path.chars().any(char::is_control)
        || path.split('/').any(|segment| segment == "..")
    {
        return Err("Use an absolute server path without parent segments or control characters.".into());
    }
    Ok(())
}

pub(crate) fn validate_container_id(id: &str) -> Result<(), String> {
    if !id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) || id.len() > 256
        || !id.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    {
        return Err("Invalid container identifier.".into());
    }
    Ok(())
}
