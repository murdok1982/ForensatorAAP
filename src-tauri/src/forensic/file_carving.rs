use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarvedFile {
    pub filename: String,
    pub size_bytes: u64,
    pub file_type: String,
    pub offset: u64,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCarvingResult {
    pub source: String,
    pub output_dir: String,
    pub files_recovered: Vec<CarvedFile>,
    pub total_files: usize,
    pub total_bytes_recovered: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoRecSignature {
    pub name: String,
    pub header: String,
    pub extension: String,
}

pub fn default_signatures() -> Vec<PhotoRecSignature> {
    vec![
        PhotoRecSignature {
            name: "JPEG".to_string(),
            header: "FFD8FF".to_string(),
            extension: "jpg".to_string(),
        },
        PhotoRecSignature {
            name: "PNG".to_string(),
            header: "89504E47".to_string(),
            extension: "png".to_string(),
        },
        PhotoRecSignature {
            name: "PDF".to_string(),
            header: "25504446".to_string(),
            extension: "pdf".to_string(),
        },
        PhotoRecSignature {
            name: "ZIP".to_string(),
            header: "504B0304".to_string(),
            extension: "zip".to_string(),
        },
        PhotoRecSignature {
            name: "RAR".to_string(),
            header: "52617221".to_string(),
            extension: "rar".to_string(),
        },
        PhotoRecSignature {
            name: "DOCX".to_string(),
            header: "504B0304".to_string(),
            extension: "docx".to_string(),
        },
        PhotoRecSignature {
            name: "GIF".to_string(),
            header: "47494638".to_string(),
            extension: "gif".to_string(),
        },
        PhotoRecSignature {
            name: "BMP".to_string(),
            header: "424D".to_string(),
            extension: "bmp".to_string(),
        },
        PhotoRecSignature {
            name: "TIFF".to_string(),
            header: "49492A00".to_string(),
            extension: "tiff".to_string(),
        },
        PhotoRecSignature {
            name: "EXE/PE".to_string(),
            header: "4D5A".to_string(),
            extension: "exe".to_string(),
        },
        PhotoRecSignature {
            name: "ELF".to_string(),
            header: "7F454C46".to_string(),
            extension: "elf".to_string(),
        },
        PhotoRecSignature {
            name: "SQLite".to_string(),
            header: "53514C69746520666F726D6174203300".to_string(),
            extension: "db".to_string(),
        },
        PhotoRecSignature {
            name: "PST".to_string(),
            header: "2142444E".to_string(),
            extension: "pst".to_string(),
        },
        PhotoRecSignature {
            name: "PCAP".to_string(),
            header: "D4C3B2A1".to_string(),
            extension: "pcap".to_string(),
        },
        PhotoRecSignature {
            name: "7ZIP".to_string(),
            header: "377ABCAF271C".to_string(),
            extension: "7z".to_string(),
        },
    ]
}

pub async fn carve_with_photorec(image: &str, output_dir: &str) -> Result<FileCarvingResult> {
    tokio::fs::create_dir_all(output_dir).await?;

    let output = Command::new("photorec")
        .arg("/cmd")
        .arg(image)
        .arg(format!("output,{}", output_dir))
        .arg("fileopt,srw,enable")
        .arg("options,paranoid,keep_corrupted_file,no")
        .arg("search")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("photorec failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        log::warn!("photorec stderr: {}", stderr);
    }

    let files_recovered = scan_output_directory(output_dir).await?;
    let total_bytes: u64 = files_recovered.iter().map(|f| f.size_bytes).sum();
    let total_files = files_recovered.len();

    Ok(FileCarvingResult {
        source: image.to_string(),
        output_dir: output_dir.to_string(),
        files_recovered,
        total_files,
        total_bytes_recovered: total_bytes,
    })
}

pub async fn carve_by_signatures(
    image: &str,
    output_dir: &str,
    signatures: &[PhotoRecSignature],
) -> Result<FileCarvingResult> {
    tokio::fs::create_dir_all(output_dir).await?;

    let mut file = tokio::fs::File::open(image).await?;
    let metadata = tokio::fs::metadata(image).await?;
    let file_size = metadata.len();

    let mut files_recovered = Vec::new();
    let mut buffer = vec![0u8; 64 * 1024 * 1024];
    let mut position: u64 = 0;

    use tokio::io::AsyncReadExt;

    while position < file_size {
        let bytes_read = file.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }

        for sig in signatures {
            let header_bytes = match hex::decode(&sig.header) {
                Ok(b) => b,
                Err(_) => continue,
            };

            let mut search_pos = 0usize;
            while let Some(found_at) =
                find_subsequence(&buffer[..bytes_read], &header_bytes, search_pos)
            {
                let abs_offset = position + found_at as u64;
                let filename = format!("carved_{}_{}.{}", abs_offset, sig.name, sig.extension);
                let dest_path = format!("{}/{}", output_dir, filename);

                let carved_size = estimate_carved_size(&buffer, found_at, sig);

                if found_at + carved_size <= bytes_read {
                    let data = &buffer[found_at..found_at + carved_size];
                    tokio::fs::write(&dest_path, data).await?;

                    files_recovered.push(CarvedFile {
                        filename: filename.clone(),
                        size_bytes: carved_size as u64,
                        file_type: sig.name.clone(),
                        offset: abs_offset,
                        path: dest_path,
                    });
                }

                search_pos = found_at + header_bytes.len();
            }
        }

        position += bytes_read as u64;
    }

    let total_bytes: u64 = files_recovered.iter().map(|f| f.size_bytes).sum();
    let total_files = files_recovered.len();

    Ok(FileCarvingResult {
        source: image.to_string(),
        output_dir: output_dir.to_string(),
        files_recovered,
        total_files,
        total_bytes_recovered: total_bytes,
    })
}

fn find_subsequence(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.is_empty() || start >= haystack.len() {
        return None;
    }
    haystack[start..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|pos| pos + start)
}

fn estimate_carved_size(buffer: &[u8], start: usize, sig: &PhotoRecSignature) -> usize {
    let remaining = buffer.len() - start;
    match sig.extension.as_str() {
        "jpg" => {
            let marker = [0xFF, 0xD9];
            find_end_marker(buffer, start + 2, &marker).unwrap_or(remaining.min(10 * 1024 * 1024))
        }
        "png" => {
            let marker = [0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82];
            find_end_marker(buffer, start + 8, &marker)
                .map(|p| p + marker.len())
                .unwrap_or(remaining.min(50 * 1024 * 1024))
        }
        "pdf" => {
            let marker = b"%%EOF";
            find_end_marker(buffer, start + 5, marker)
                .map(|p| p + marker.len())
                .unwrap_or(remaining.min(100 * 1024 * 1024))
        }
        _ => remaining.min(5 * 1024 * 1024),
    }
}

fn find_end_marker(buffer: &[u8], start: usize, marker: &[u8]) -> Option<usize> {
    if marker.is_empty() || start >= buffer.len() {
        return None;
    }
    buffer[start..]
        .windows(marker.len())
        .position(|window| window == marker)
        .map(|pos| pos + start)
}

async fn scan_output_directory(output_dir: &str) -> Result<Vec<CarvedFile>> {
    let mut files = Vec::new();
    let mut entries = tokio::fs::read_dir(output_dir).await?;

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        let metadata = entry.metadata().await?;

        if metadata.is_file() {
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("unknown")
                .to_string();

            files.push(CarvedFile {
                filename: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                size_bytes: metadata.len(),
                file_type: extension,
                offset: 0,
                path: path.to_string_lossy().to_string(),
            });
        }

        if metadata.is_dir() {
            let sub_files = Box::pin(scan_output_directory(&path.to_string_lossy())).await?;
            files.extend(sub_files);
        }
    }

    Ok(files)
}
