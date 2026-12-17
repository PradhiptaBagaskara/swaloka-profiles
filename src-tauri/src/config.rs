use std::path::PathBuf;

pub fn parse_data_dir_from_args<I, S>(args: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        let arg = arg.as_ref();
        if arg == "--data-dir" {
            return iter.next().and_then(|value| {
                let value = value.as_ref();
                if value.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(value))
                }
            });
        }
        if let Some(value) = arg.strip_prefix("--data-dir=") {
            if value.is_empty() {
                return None;
            }
            return Some(PathBuf::from(value));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_separated_argument() {
        let args = ["swaloka-profiles", "--data-dir", "/tmp/swaloka-test"];
        assert_eq!(
            parse_data_dir_from_args(args),
            Some(PathBuf::from("/tmp/swaloka-test"))
        );
    }

    #[test]
    fn parses_equals_argument() {
        let args = ["swaloka-profiles", "--data-dir=/tmp/swaloka-test"];
        assert_eq!(
            parse_data_dir_from_args(args),
            Some(PathBuf::from("/tmp/swaloka-test"))
        );
    }

    #[test]
    fn ignores_other_arguments_before_data_dir() {
        let args = ["swaloka-profiles", "--foo", "bar", "--data-dir", "/data/here"];
        assert_eq!(
            parse_data_dir_from_args(args),
            Some(PathBuf::from("/data/here"))
        );
    }

    #[test]
    fn returns_none_without_argument() {
        let args = ["swaloka-profiles", "--foo", "bar"];
        assert_eq!(parse_data_dir_from_args(args), None);
    }

    #[test]
    fn returns_none_for_empty_value() {
        let args = ["swaloka-profiles", "--data-dir="];
        assert_eq!(parse_data_dir_from_args(args), None);
    }
}
