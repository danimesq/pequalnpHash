//! pequalnpHash native command-line interface.
use pequalnphash::{digest, digest_with_variant_id, encode_raw, Input, Mode, Variant};
use std::{env, fs, path::{Path, PathBuf}, process};

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }

fn base32(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
    let (mut output, mut accumulator, mut bits) = (String::from("b"), 0u32, 0u32);
    for byte in bytes {
        accumulator = (accumulator << 8) | *byte as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            output.push(ALPHABET[((accumulator >> bits) & 31) as usize] as char);
        }
        accumulator &= (1 << bits) - 1;
    }
    if bits > 0 { output.push(ALPHABET[((accumulator << (5 - bits)) & 31) as usize] as char); }
    output
}

fn varint(mut value: u64, output: &mut Vec<u8>) {
    while value >= 128 { output.push((value as u8) | 128); value >>= 7; }
    output.push(value as u8);
}

fn bytes_field(field: u8, value: &[u8], output: &mut Vec<u8>) {
    varint(((field as u64) << 3) | 2, output);
    varint(value.len() as u64, output);
    output.extend_from_slice(value);
}

fn block_cid(variant: Variant, codec: u64, block: &[u8], include_variant_id: bool) -> Result<Vec<u8>, String> {
    let input = Input { context: b"pequalnpHash/unixfs-block", payload: block, ..Default::default() };
    let digest = digest_with_variant_id(variant, Mode::Deterministic, &input, include_variant_id).map_err(|error| error.to_string())?;
    let mut cid = Vec::new();
    varint(1, &mut cid); varint(codec, &mut cid);
    varint(variant.multicodec(), &mut cid);
    varint(digest.len() as u64, &mut cid);
    cid.extend_from_slice(&digest);
    Ok(cid)
}

#[derive(Clone)]
struct Child { cid: Vec<u8>, data_size: u64, total_size: u64 }

fn unixfs(variant: Variant, data: &[u8], include_variant_id: bool) -> Result<(Vec<u8>, Vec<(Vec<u8>, Vec<u8>)>), String> {
    const CHUNK_SIZE: usize = 256 * 1024;
    const MAX_LINKS: usize = 174;
    let chunks: Vec<&[u8]> = if data.is_empty() { vec![data] } else { data.chunks(CHUNK_SIZE).collect() };
    let mut blocks = Vec::new();
    let mut level = Vec::new();
    for chunk in chunks {
        let cid = block_cid(variant, 0x55, chunk, include_variant_id)?;
        blocks.push((cid.clone(), chunk.to_vec()));
        level.push(Child { cid, data_size: chunk.len() as u64, total_size: chunk.len() as u64 });
    }
    if level.len() == 1 { return Ok((level.remove(0).cid, blocks)); }

    while level.len() > 1 {
        let mut next_level = Vec::new();
        for group in level.chunks(MAX_LINKS) {
            let file_size: u64 = group.iter().map(|child| child.data_size).sum();
            let mut unixfs_data = Vec::new();
            varint(8, &mut unixfs_data); varint(2, &mut unixfs_data);
            varint(24, &mut unixfs_data); varint(file_size, &mut unixfs_data);
            let mut packed_block_sizes = Vec::new();
            for child in group { varint(child.data_size, &mut packed_block_sizes); }
            bytes_field(4, &packed_block_sizes, &mut unixfs_data);

            let mut pb_node = Vec::new();
            for child in group {
                let mut pb_link = Vec::new();
                bytes_field(1, &child.cid, &mut pb_link);
                varint(24, &mut pb_link); varint(child.total_size, &mut pb_link);
                bytes_field(2, &pb_link, &mut pb_node);
            }
            bytes_field(1, &unixfs_data, &mut pb_node);
            let cid = block_cid(variant, 0x70, &pb_node, include_variant_id)?;
            let total_size = pb_node.len() as u64 + group.iter().map(|child| child.total_size).sum::<u64>();
            blocks.push((cid.clone(), pb_node));
            next_level.push(Child { cid, data_size: file_size, total_size });
        }
        level = next_level;
    }
    Ok((level.remove(0).cid, blocks))
}

fn store_blocks(directory: &Path, blocks: &[(Vec<u8>, Vec<u8>)]) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    for (cid, data) in blocks {
        fs::write(directory.join(base32(cid)), data).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn print_help() {
    println!("pequalnphash {} - experimental parallel multi-hash CLI

USAGE:
  pequalnphash hash --variant <1|2|3> (--text TEXT | --file PATH) [OPTIONS]

OPTIONS:
  --format <raw|cid>       Output encoding (default: raw)
  --codec <raw|unixfs>     CID content layout (default: raw)
  --blockstore DIR         Persist UnixFS DAG blocks in DIR
  -h, --help               Print this help
  --version                Print version

UnixFS profile: CIDv1, 256 KiB chunks, balanced DAG, raw leaves, width 174.
CID generation is deterministic; salt and nonce are not used by this CLI profile.",
        env!("CARGO_PKG_VERSION"));
}

fn next_value(args: &[String], index: &mut usize) -> String {
    *index += 1;
    args.get(*index).cloned().unwrap_or_else(|| usage())
}

fn usage() -> ! {
    eprintln!("Invalid arguments. Run 'pequalnphash --help' for usage.");
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" { print_help(); return; }
    if args[0] == "--version" || args[0] == "-V" {
        println!("{}", env!("CARGO_PKG_VERSION")); return;
    }
    if args[0] != "hash" { usage(); }

    let (mut variant, mut text, mut file, mut format, mut codec, mut blockstore) =
        (None, None, None, String::from("raw"), String::from("raw"), None::<PathBuf>);
    // Deliberately omitted from --help: compatibility switch for legacy frame v1.
    let mut include_variant_id = false;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--variant" => variant = Some(match next_value(&args, &mut index).as_str() {
                "1" => Variant::Hash1, "2" => Variant::Hash2, "3" => Variant::Hash3, _ => usage(),
            }),
            "--text" => text = Some(next_value(&args, &mut index)),
            "--file" => file = Some(PathBuf::from(next_value(&args, &mut index))),
            "--format" => format = next_value(&args, &mut index),
            "--codec" => codec = next_value(&args, &mut index),
            "--blockstore" => blockstore = Some(PathBuf::from(next_value(&args, &mut index))),
            "--include-variant-id" => include_variant_id = true,
            _ => usage(),
        }
        index += 1;
    }

    if text.is_some() == file.is_some()
        || !["raw", "cid"].contains(&format.as_str())
        || !["raw", "unixfs"].contains(&codec.as_str()) { usage(); }
    if format == "raw" && codec != "raw" {
        eprintln!("UnixFS is a CIDv1 file layout; select --format cid.");
        process::exit(2);
    }

    let variant = variant.unwrap_or_else(|| usage());
    let data = match (text, file) {
        (Some(value), None) => value.into_bytes(),
        (None, Some(path)) => fs::read(path).unwrap_or_else(|error| {
            eprintln!("Could not read input file: {error}"); process::exit(1);
        }),
        _ => unreachable!(),
    };

    if format == "raw" {
        let input = Input { context: b"pequalnpHash/content", payload: &data, ..Default::default() };
        let digest = digest_with_variant_id(variant, Mode::Deterministic, &input, include_variant_id).unwrap_or_else(|error| {
            eprintln!("Hash failed: {error}"); process::exit(1);
        });
        let raw = encode_raw(variant, &digest).expect("digest length is defined by the variant");
        println!("24x{}{}", variant as u8, hex(&raw[4..]));
        return;
    }

    if codec == "raw" {
        let input = Input { context: b"pequalnpHash/content", payload: &data, ..Default::default() };
        let digest = digest(variant, Mode::Deterministic, &input).unwrap_or_else(|error| {
            eprintln!("Hash failed: {error}"); process::exit(1);
        });
        let mut cid = Vec::new();
        varint(1, &mut cid); varint(0x55, &mut cid);
        varint(variant.multicodec(), &mut cid);
        varint(digest.len() as u64, &mut cid);
        cid.extend_from_slice(&digest);
        println!("{}", base32(&cid));
        return;
    }

    let (root_cid, blocks) = unixfs(variant, &data, include_variant_id).unwrap_or_else(|error| {
        eprintln!("UnixFS import failed: {error}"); process::exit(1);
    });
    if let Some(directory) = blockstore {
        store_blocks(&directory, &blocks).unwrap_or_else(|error| {
            eprintln!("Could not persist UnixFS blocks: {error}"); process::exit(1);
        });
    }
    println!("{}", base32(&root_cid));
    eprintln!("UnixFS file DAG: {} block(s); 256 KiB fixed chunks; balanced layout; raw leaves; width 174.", blocks.len());
}
