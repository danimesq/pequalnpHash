//! pequalnpHash native command-line interface.
use pequalnphash::{digest, encode_raw, Input, Mode, Variant};
use std::{env, fs, path::{Path,PathBuf}, process};

fn hex(bytes:&[u8])->String{bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn base32(bytes:&[u8])->String{
 const A:&[u8;32]=b"abcdefghijklmnopqrstuvwxyz234567";let(mut out,mut acc,mut bits)=(String::from("b"),0u32,0u32);
 for byte in bytes{acc=(acc<<8)|*byte as u32;bits+=8;while bits>=5{bits-=5;out.push(A[((acc>>bits)&31)as usize]as char);}acc&=(1<<bits)-1;}
 if bits>0{out.push(A[((acc<<(5-bits))&31)as usize]as char);}out
}
fn varint(mut n:u64,out:&mut Vec<u8>){while n>=128{out.push((n as u8)|128);n>>=7;}out.push(n as u8);}
fn bytes_field(field:u8,value:&[u8],out:&mut Vec<u8>){varint(((field as u64)<<3)|2,out);varint(value.len() as u64,out);out.extend_from_slice(value);}
fn block_cid(v:Variant,codec:u64,block:&[u8])->Result<Vec<u8>,String>{
 let input=Input{context:b"pequalnpHash/unixfs-block",payload:block,..Default::default()};
 let d=digest(v,Mode::Deterministic,&input).map_err(|e|e.to_string())?;
 let mut out=Vec::new();varint(1,&mut out);varint(codec,&mut out);varint(v.multicodec(),&mut out);varint(d.len() as u64,&mut out);out.extend_from_slice(&d);Ok(out)
}
#[derive(Clone)]struct Child{cid:Vec<u8>,data:u64,total:u64}
fn unixfs(v:Variant,data:&[u8])->Result<(Vec<u8>,Vec<(Vec<u8>,Vec<u8>)>),String>{
 const CHUNK:usize=262144;const WIDTH:usize=174;let mut blocks=Vec::new();let chunks:Vec<&[u8]>=if data.is_empty(){vec![data]}else{data.chunks(CHUNK).collect()};
 let mut level=Vec::new();
 for chunk in chunks{let id=block_cid(v,0x55,chunk)?;blocks.push((id.clone(),chunk.to_vec()));level.push(Child{cid:id,data:chunk.len() as u64,total:chunk.len() as u64});}
 if level.len()==1{return Ok((level.remove(0).cid,blocks));}
 while level.len()>1{let mut next=Vec::new();for group in level.chunks(WIDTH){
  let content:u64=group.iter().map(|x|x.data).sum();let mut unixfs=Vec::new();
  varint(8,&mut unixfs);varint(2,&mut unixfs);varint(24,&mut unixfs);varint(content,&mut unixfs);
  let mut packed=Vec::new();for child in group{varint(child.data,&mut packed);}bytes_field(4,&packed,&mut unixfs);
  let mut node=Vec::new();
  for child in group{let mut link=Vec::new();bytes_field(1,&child.cid,&mut link);varint(24,&mut link);varint(child.total,&mut link);bytes_field(2,&link,&mut node);}
  bytes_field(1,&unixfs,&mut node);
  let id=block_cid(v,0x70,&node)?;let total=node.len() as u64+group.iter().map(|x|x.total).sum::<u64>();
  blocks.push((id.clone(),node));next.push(Child{cid:id,data:content,total});
 }level=next;}
 Ok((level.remove(0).cid,blocks))
}
fn store(path:&Path,blocks:&[(Vec<u8>,Vec<u8>)])->Result<(),String>{
 fs::create_dir_all(path).map_err(|e|e.to_string())?;
 for(id,data)in blocks{fs::write(path.join(base32(id)),data).map_err(|e|e.to_string())?;}Ok(())
}
fn usage()->!{eprintln!("pequalnphash - experimental parallel multi-hash CLI\n\nUSAGE:\n  pequalnphash hash --variant <1|2|3> (--text TEXT | --file PATH) [--format raw|cid] [--codec raw|unixfs] [--blockstore DIR]\n\nCID output is deterministic. UnixFS profile: 256 KiB chunks, balanced DAG, raw leaves, width 174.");process::exit(2)}
fn main(){
 let args:Vec<String>=env::args().skip(1).collect();if args.is_empty()||args[0]=="--help"||args[0]=="-h"{usage()}if args[0]!="hash"{usage()}
 let(mut variant,mut text,mut file,mut format,mut codec,mut blockstore)=(None,None,None,"raw".to_string(),"raw".to_string(),None::<PathBuf>);let mut i=1;
 while i<args.len(){let mut next=||{i+=1;args.get(i).cloned().unwrap_or_else(||usage())};match args[i].as_str(){
 "--variant"=>variant=Some(match next().as_str(){"1"=>Variant::Hash1,"2"=>Variant::Hash2,"3"=>Variant::Hash3,_=>usage()}),
 "--text"=>text=Some(next()),"--file"=>file=Some(PathBuf::from(next())),
 "--format"=>format=next(),"--codec"=>codec=next(),"--blockstore"=>blockstore=Some(PathBuf::from(next())),_=>usage()}i+=1;}
 if text.is_some()==file.is_some()||!["raw","cid"].contains(&format.as_str())||!["raw","unixfs"].contains(&codec.as_str()){usage()}
 if format=="raw"&&codec!="raw"{eprintln!("UnixFS is a CIDv1 file layout; select --format cid");process::exit(2)}
 let v=variant.unwrap_or_else(||usage());let data=match(text,file){(Some(s),None)=>s.into_bytes(),(None,Some(p))=>fs::read(p).unwrap_or_else(|e|{eprintln!("read failed: {e}");process::exit(1)}),_=>unreachable!()};
 if format=="raw"{let input=Input{context:b"pequalnpHash/content",payload:&data,..Default::default()};let d=digest(v,Mode::Deterministic,&input).unwrap_or_else(|e|{eprintln!("hash failed: {e}");process::exit(1)});let raw=encode_raw(v,&d).unwrap();println!("24x{}{}",v as u8,hex(&raw[4..]));return;}
 if codec=="raw"{let input=Input{context:b"pequalnpHash/content",payload:&data,..Default::default()};let d=digest(v,Mode::Deterministic,&input).unwrap_or_else(|e|{eprintln!("hash failed: {e}");process::exit(1)});let mut cid=Vec::new();varint(1,&mut cid);varint(0x55,&mut cid);varint(v.multicodec(),&mut cid);varint(d.len() as u64,&mut cid);cid.extend_from_slice(&d);println!("{}",base32(&cid));return;}
 let(root,blocks)=unixfs(v,&data).unwrap_or_else(|e|{eprintln!("UnixFS import failed: {e}");process::exit(1)});
 if let Some(path)=blockstore{store(&path,&blocks).unwrap_or_else(|e|{eprintln!("blockstore write failed: {e}");process::exit(1)});}
 println!("{}",base32(&root));eprintln!("UnixFS file DAG: {} blocks; 256 KiB fixed chunks; balanced layout; raw leaves; width 174.",blocks.len());
}
