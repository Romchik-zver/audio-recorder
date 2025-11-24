use chrono::Local;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc;

pub fn recording_voice() -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let input_device = host.default_input_device().expect("No input device");
    let config = input_device.default_input_config()?.config();

    println!("Запись с: {}", input_device.name()?);

    std::fs::create_dir_all("recordings")?;
    let filename = format!(
        "recordings/{}.wav",
        Local::now().format("%Y-%m-%d_%H-%M-%S")
    );

    let wav_writer = std::sync::Arc::new(std::sync::Mutex::new(Some(hound::WavWriter::create(
        &filename,
        hound::WavSpec {
            channels: config.channels,
            sample_rate: config.sample_rate.0,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?)));

    let wav_writer_clone = wav_writer.clone();

    let stream = input_device.build_input_stream(
        &config,
        move |data: &[f32], _: &_| {
            let mut writer_guard = wav_writer_clone.lock().unwrap();
            if let Some(writer) = writer_guard.as_mut() {
                for &sample in data {
                    // ПРАВИЛЬНАЯ КОНВЕРТАЦИЯ С УЧЕТОМ ГРОМКОСТИ
                    let amplified_sample = sample * 2.0;
                    let sample_i16 = (amplified_sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                    let _ = writer.write_sample(sample_i16);
                }
            }
        },
        |err| eprintln!("Ошибка: {}", err),
        None,
    )?;

    stream.play()?;
    println!("Запись начата... Нажми Ctrl+C для остановки");

    let (tx, rx) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = tx.send(());
    })?;
    rx.recv()?;

    let mut writer_guard = wav_writer.lock().unwrap();
    if let Some(writer) = writer_guard.take() {
        writer.finalize()?;
    }

    println!("Сохранено в: {}", filename);
    Ok(())
}

// let output_device = host.default_output_device().expect("no output device available");

// let mut out_supported_configs_range = output_device.supported_output_configs()
//     .expect("error while querying configs");
// let out_supported_config = out_supported_configs_range.next()
//     .expect("no supported config?!")
//     .with_max_sample_rate();

// let stream = output_device.build_output_stream(
//     &config,
//     move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
//         // react to stream events and read or write stream data here.
//     },
//     move |err| {
//         // react to errors here.
//     },
//     None // None=blocking, Some(Duration)=timeout
// );
