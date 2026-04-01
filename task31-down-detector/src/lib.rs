#![forbid(unsafe_code)]
use reqwest::blocking::Client;
use std::fs::File;
use std::io::Write;
use std::process::Command;

// Трейт Pinger
pub trait Pinger {
    fn ping_sites(&self, sites: &[&str]) -> Vec<(String, bool)>;
}

// Трейт для вывода результатов
pub trait Writer {
    fn write(&self, text: &str);
}

// Реализация через системный ping
pub struct SystemPinger;

impl Pinger for SystemPinger {
    fn ping_sites(&self, sites: &[&str]) -> Vec<(String, bool)> {
        sites
            .iter()
            .map(|site| {
                let status = SystemPinger::ping(site);
                (site.to_string(), status)
            })
            .collect()
    }
}

impl SystemPinger {
    fn ping(url: &str) -> bool {
        let ping_arg = if cfg!(target_os = "windows") {
            "-n"
        } else {
            "-c"
        };

        Command::new("ping")
            .args([ping_arg, "1", url])
            .output()
            .is_ok_and(|out| out.status.success())
    }
}

// Реализация через Reqwest
// Структура содержит одно поле: созданный при инициализации клиент
#[derive(Default)]
pub struct ReqwestPinger {
    client: Client,
}

impl ReqwestPinger {
    pub fn new() -> Self {
        ReqwestPinger {
            client: Client::new(),
        }
    }
}

impl Pinger for ReqwestPinger {
    fn ping_sites(&self, sites: &[&str]) -> Vec<(String, bool)> {
        sites
            .iter()
            .map(|site| {
                let status = self
                    .client
                    .head(format!("http://{}", &site))
                    .send()
                    .is_ok_and(|resp| resp.status().is_success());
                (site.to_string(), status)
            })
            .collect()
    }
}

// Реализация Writer для консоли
pub struct ConsoleWriter;

impl Writer for ConsoleWriter {
    fn write(&self, text: &str) {
        println!("{}", text);
    }
}

// Реализация Writer для файла
// Структура содержит одно поле: адрес файла для записи
pub struct FileWriter {
    file: File,
}

impl FileWriter {
    pub fn from_path(path: &str) -> Self {
        let file = File::options()
            .create(true)
            .append(true)
            .open(path)
            .expect("Не удалось открыть файл");

        FileWriter { file }
    }
}

impl Writer for FileWriter {
    fn write(&self, text: &str) {
        writeln!(&self.file, "{}", text).expect("Не удалось записать в файл");
    }
}

// Основная функция для проверки сайтов и вывода
pub fn check_and_report(sites: &[&str], pinger: impl Pinger, writer: impl Writer) {
    let (available, unavailable) = pinger
        .ping_sites(sites)
        .into_iter()
        .partition::<Vec<_>, _>(|(_, status)| *status);

    writer.write("Доступные сайты:");
    for (site, _) in available {
        writer.write(&site);
    }

    writer.write("Недоступные сайты:");
    for (site, _) in unavailable {
        writer.write(&site);
    }
}
