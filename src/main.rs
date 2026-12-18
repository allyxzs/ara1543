use ara1543::web::handle;
use ara1543::*;
use std::io::{Read,Write};
use std::net::TcpListener;
fn print_result(r:&Result_,lang:&str){
  println!("{}",result_json(r));
  for code in &r.notes{println!("- {}",note_text(code,lang));}
}
fn main(){
  let args:Vec<String>=std::env::args().skip(1).collect();
  let cmd=args.first().map(|s|s.as_str()).unwrap_or("demo");
  let lang=args.windows(2).find(|w|w[0]=="--lang").map(|w|w[1].as_str()).unwrap_or("en");
  let lang=if ["pt","es"].contains(&lang){lang}else{"en"};
  match cmd{
    "--version"|"version"=>println!("ara{N} 1.0.0"),
    "demo"=>{let input=demo_input();println!("{}",input_json(&input));
      print_result(&analyze(&input).unwrap(),lang);}
    c if c==CMD||c=="analyze"=>{
      let file=args.iter().skip(1).find(|x|!x.starts_with("--")&&x.as_str()!=lang);
      let Some(file)=file else{eprintln!("usage: ara{N} {CMD} <file.json>");std::process::exit(2);};
      let text=std::fs::read_to_string(file).unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(1);});
      match parse_input(&text).and_then(|i|analyze(&i)){
        Ok(r)=>print_result(&r,lang),
        Err(e)=>{eprintln!("error: {e}");std::process::exit(1);}}}
    "grafico"=>{let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
      std::fs::write(out,grafico()).unwrap();println!("{out}");}
    "serve"=>{
      let port:u16=args.windows(2).find(|w|w[0]=="--port")
        .and_then(|w|w[1].parse().ok()).unwrap_or(PORT);
      let listener=TcpListener::bind(("127.0.0.1",port)).unwrap();
      println!("ARA {N} {NAME} at http://127.0.0.1:{port}/");
      for stream in listener.incoming(){ if let Ok(mut s)=stream{
        let mut buf=[0u8;65536]; let read=s.read(&mut buf).unwrap_or(0);
        let req=String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts=req.split_whitespace();
        let method=parts.next().unwrap_or("GET").to_string();
        let path=parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
        let body=req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        let (code,ctype,payload)=handle(&method,&path,&body);
        let resp=format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",payload.len());
        let _=s.write_all(resp.as_bytes()); } }}
    _=>{eprintln!("commands: demo | {CMD} <file.json> | grafico [path] | serve [--port N] | --version");
      std::process::exit(2);}
  }
}
