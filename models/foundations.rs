use std::{fs,io::Write,time::Instant,str::FromStr};
use aws_lc_rs::{aead,digest};
fn p(mut v:Vec<f64>)->String{v.sort_by(f64::total_cmp);format!("median {:.2} ms, 95% {:.2} ms",v[v.len()/2],v[v.len()*95/100])}
fn main(){
 for s in ["99999999999999999999999999999999999999","0.00000000000000000000000000000000000001","123456789012345678901234567890.12345678"]{println!("rust_decimal {s} -> {:?}",rust_decimal::Decimal::from_str_exact(s).map(|x|x.to_string()));
  println!("bigdecimal   -> {}",bigdecimal::BigDecimal::from_str(s).map(|x|(x.to_plain_string()==s).to_string()).unwrap())}
 let d=std::env::args().nth(1).unwrap();fs::create_dir_all(&d).unwrap();
 let k=aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_256_GCM,&[7;32]).unwrap());
 let mut t=vec![];for i in 0..400u32{let a=Instant::now();let mut b=vec![b'x';2048];let mut n=[0u8;12];n[..4].copy_from_slice(&i.to_be_bytes());
  k.seal_in_place_append_tag(aead::Nonce::assume_unique_for_key(n),aead::Aad::empty(),&mut b).unwrap();let _=digest::digest(&digest::SHA256,&b);
  let tmp=format!("{d}/t{i}");let mut f=fs::File::create(&tmp).unwrap();f.write_all(&b).unwrap();f.sync_all().unwrap();fs::hard_link(&tmp,format!("{d}/{i:010}")).unwrap();fs::remove_file(&tmp).unwrap();fs::File::open(&d).unwrap().sync_all().unwrap();t.push(a.elapsed().as_secs_f64()*1e3)}
 println!("durable encrypted event of 2 KB: {}",p(t));
 let mut t=vec![];let mut key=[0u8;32];for i in 0..200{let a=Instant::now();let mut h=digest::digest(&digest::SHA256,&key);for j in 0..500u32{let mut c=digest::Context::new(&digest::SHA256);c.update(h.as_ref());c.update(&j.to_be_bytes());c.update(&[1u8;2048]);h=c.finish()}key[0]=h.as_ref()[0]^i as u8;t.push(a.elapsed().as_secs_f64()*1e3)}
 println!("check a chain of 500 events: {}",p(t));
 println!("memory {}",fs::read_to_string("/proc/self/status").unwrap().lines().find(|l|l.starts_with("VmRSS")).unwrap());
}
