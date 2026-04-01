#[cfg(test)]
mod tests {
    use detector::*;

    #[test]
    fn test_function_1() {
        let sites = vec![
            "yandex.ru",
            "github.com",
            "abobakagav.test",
            // "youtube.com",
        ];
        check_and_report(&sites, ReqwestPinger::new(), ConsoleWriter);
    }

    #[test]
    fn test_function_2() {
        let sites = vec![
            "yandex.ru",
            "github.com",
            "abobakagav.test",
            // "youtube.com",
        ];
        check_and_report(&sites, SystemPinger, ConsoleWriter);
    }

    #[test]
    fn test_function_3() {
        let sites = vec![
            "yandex.ru",
            "github.com",
            "abobakagav.test",
            // "youtube.com",
        ];
        check_and_report(
            &sites,
            SystemPinger,
            FileWriter::from_path("test_output.txt"),
        );
    }
}
