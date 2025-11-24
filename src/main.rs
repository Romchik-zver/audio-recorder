mod record;
use record::recording_voice;

fn main() {
    println!("Добро пожаловать в приложение для записи звука с устройства/микрофона");
    recording_voice().unwrap();
}
