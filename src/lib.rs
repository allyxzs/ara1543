pub mod web;
pub const N: u32 = 1543;
pub const NAME: &str = "School Rights Planner";
pub const PORT: u16 = 15430;
pub const PALETTE: &str = "#fbbf24";
pub const CMD: &str = "plan";
#[derive(Clone, Debug)]
pub struct Item { pub title:String, pub category:String, pub status:String,
  pub weight:f64, pub days:i64, pub evidence:bool, pub severity:i64 }
#[derive(Clone, Debug)]
pub struct Input { pub age:i64, pub flag:bool, pub items:Vec<Item> }
#[derive(Clone, Debug)]
pub struct Result_ { pub score:i64, pub level:String, pub total:usize, pub done:usize,
  pub urgent:usize, pub pending:usize, pub progress:usize, pub evidence_pct:i64,
  pub priorities:Vec<Item>, pub categories:Vec<(String,i64)>, pub notes:Vec<String> }
pub fn points(status:&str)->Option<f64>{ match status{
  "done"=>Some(100.0),"progress"=>Some(60.0),"pending"=>Some(25.0),
  "urgent"|"missing"=>Some(0.0),_=>None } }
pub fn demo_input()->Input{ Input{age:0,flag:false,items:vec![Item{title:"Enrollment place confirmed".into(),category:"enrollment".into(),status:"done".into(),weight:3.0,days:0,evidence:true,severity:2},
Item{title:"School meals access".into(),category:"meals".into(),status:"done".into(),weight:2.0,days:0,evidence:true,severity:2},
Item{title:"Transport route request".into(),category:"transport".into(),status:"pending".into(),weight:2.0,days:18,evidence:false,severity:3},
Item{title:"Inclusion support plan".into(),category:"inclusion".into(),status:"progress".into(),weight:4.0,days:11,evidence:true,severity:4},
Item{title:"Report card and records copy".into(),category:"records".into(),status:"pending".into(),weight:1.0,days:6,evidence:false,severity:1},
Item{title:"Anti-bullying protocol known".into(),category:"safety".into(),status:"urgent".into(),weight:3.0,days:3,evidence:false,severity:4}]} }
pub fn analyze(input:&Input)->std::result::Result<Result_,String>{
  if input.items.is_empty(){return Err("items must be a non-empty array".into());}
  if input.age<0||input.age>120{return Err("age must be 0-120".into());}
  if (N==1541||N==1542)&&input.age<1{return Err("age is required (1-120)".into());}
  let (mut tw,mut weighted)=(0.0,0.0);
  let (mut done,mut urgent,mut pending,mut progress,mut evidence)=(0,0,0,0,0);
  let mut cats:Vec<(String,f64,f64)>=Vec::new();
  for (i,it) in input.items.iter().enumerate(){
    if it.title.is_empty(){return Err(format!("items[{i}].title is required"));}
    let p=points(&it.status).ok_or_else(||format!("items[{i}].status invalid: {}",it.status))?;
    if it.weight<=0.0||it.weight>10.0{return Err(format!("items[{i}].weight must be 1-10"));}
    if it.days<0||it.days>3650{return Err(format!("items[{i}].days out of range"));}
    if it.severity<1||it.severity>5{return Err(format!("items[{i}].severity must be 1-5"));}
    tw+=it.weight; weighted+=p*it.weight;
    match it.status.as_str(){"done"=>done+=1,"urgent"|"missing"=>urgent+=1,
      "pending"=>pending+=1,_=>progress+=1}
    if it.evidence{evidence+=1;}
    if let Some(c)=cats.iter_mut().find(|c|c.0==it.category){c.1+=p*it.weight;c.2+=it.weight;}
    else{cats.push((it.category.clone(),p*it.weight,it.weight));}
  }
  let score=(weighted/tw).round() as i64;
  let level=if score>=80{"strong"}else if score>=55{"progressing"}
    else if score>=30{"attention"}else{"urgent"}.to_string();
  let evidence_pct=(100.0*evidence as f64/input.items.len() as f64).round() as i64;
  let mut pri:Vec<Item>=input.items.iter()
    .filter(|i|matches!(i.status.as_str(),"urgent"|"missing"|"pending")).cloned().collect();
  pri.sort_by(|x,y|(x.status=="pending").cmp(&(y.status=="pending"))
    .then(y.weight.partial_cmp(&x.weight).unwrap())
    .then(y.days.cmp(&x.days)).then(x.title.cmp(&y.title)));
  pri.truncate(5);
  cats.sort_by(|x,y|x.0.cmp(&y.0));
  let categories=cats.iter().map(|c|(c.0.clone(),(c.1/c.2).round() as i64)).collect();
  let mut notes=vec!["disclaimer".to_string()];
  if N==1541{ if input.age>=80{notes.push("age80".into());}
    if input.age>=65{notes.push("transport65".into());} }
  if N==1542{ notes.push(if input.age<12{"child"}else if input.age<18{"adolescent"}
    else{"adult_out"}.into()); }
  if input.items.iter().any(|i|i.days>15&&i.status!="done"){notes.push("waiting_long".into());}
  let mut seen:Vec<(String,usize)>=Vec::new();
  for it in &input.items{ if it.status!="done"{
    if let Some(s)=seen.iter_mut().find(|s|s.0==it.category){s.1+=1;}
    else{seen.push((it.category.clone(),1));} } }
  if seen.iter().any(|s|s.1>=2){notes.push("pattern_repeat".into());}
  if input.items.iter().any(|i|i.severity>=5&&i.status=="urgent"){notes.push("severity_high".into());}
  if input.flag{notes.push("retaliation".into());}
  notes.push(if evidence_pct<50{"evidence_low"}else{"evidence_good"}.into());
  Ok(Result_{score,level,total:input.items.len(),done,urgent,pending,progress,
    evidence_pct,priorities:pri,categories,notes})
}
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"")
  .replace('\n',"\\n") }
pub fn item_json(i:&Item)->String{ format!(
  "{{\"title\":\"{}\",\"category\":\"{}\",\"status\":\"{}\",\"weight\":{},\"days\":{},\"evidence\":{},\"severity\":{}}}",
  esc(&i.title),esc(&i.category),esc(&i.status),i.weight,i.days,i.evidence,i.severity) }
pub fn input_json(input:&Input)->String{ format!(
  "{{\"age\":{},\"flag\":{},\"items\":[{}]}}",input.age,input.flag,
  input.items.iter().map(item_json).collect::<Vec<_>>().join(",")) }
pub fn result_json(r:&Result_)->String{
  let pri=r.priorities.iter().map(|i|format!(
    "{{\"title\":\"{}\",\"category\":\"{}\",\"status\":\"{}\",\"days\":{},\"severity\":{}}}",
    esc(&i.title),esc(&i.category),esc(&i.status),i.days,i.severity)).collect::<Vec<_>>().join(",");
  let cats=r.categories.iter().map(|c|format!(
    "{{\"category\":\"{}\",\"score\":{}}}",esc(&c.0),c.1)).collect::<Vec<_>>().join(",");
  let notes=r.notes.iter().map(|x|format!("\"{}\"",x)).collect::<Vec<_>>().join(",");
  format!("{{\"agente\":\"ara{}\",\"score\":{},\"level\":\"{}\",\"counts\":{{\"total\":{},\"done\":{},\"urgent\":{},\"pending\":{},\"progress\":{}}},\"evidence_pct\":{},\"priorities\":[{}],\"categories\":[{}],\"notes\":[{}],\"reference_date\":\"2026-12-18\"}}",
    N,r.score,r.level,r.total,r.done,r.urgent,r.pending,r.progress,r.evidence_pct,pri,cats,notes)
}
fn field_str(obj:&str,key:&str)->String{
  let pat=format!("\"{}\"",key);
  if let Some(pos)=obj.find(&pat){ let rest=&obj[pos+pat.len()..];
    if let Some(q)=rest.find('"'){ let mut out=String::new(); let mut chars=rest[q+1..].chars();
      while let Some(c)=chars.next(){ match c{ '\\'=>{if let Some(n)=chars.next(){out.push(n);}}
        '"'=>break, _=>out.push(c) } }
      return out; } }
  String::new()
}
fn field_num(obj:&str,key:&str,default:f64)->f64{
  let pat=format!("\"{}\"",key);
  if let Some(pos)=obj.find(&pat){ let rest=&obj[pos+pat.len()..];
    if let Some(colon)=rest.find(':'){ let tail=rest[colon+1..].trim_start();
      let num:String=tail.chars().take_while(|c|c.is_ascii_digit()||*c=='-'||*c=='.').collect();
      if let Ok(v)=num.parse(){return v;} } }
  default
}
fn field_bool(obj:&str,key:&str)->bool{
  let pat=format!("\"{}\"",key);
  if let Some(pos)=obj.find(&pat){ let rest=&obj[pos+pat.len()..];
    if let Some(colon)=rest.find(':'){ return rest[colon+1..].trim_start().starts_with("true"); } }
  false
}
pub fn parse_input(text:&str)->std::result::Result<Input,String>{
  let items_pos=text.find("\"items\"").ok_or("missing items")?;
  let head=&text[..items_pos];
  let age=field_num(head,"age",0.0) as i64;
  let flag=field_bool(head,"flag");
  let arr=&text[items_pos..];
  let start=arr.find('[').ok_or("items must be an array")?;
  let mut items=Vec::new(); let bytes=arr.as_bytes(); let mut i=start+1;
  while i<bytes.len(){
    while i<bytes.len()&&(bytes[i] as char).is_whitespace()||bytes[i]==b','{i+=1;}
    if i>=bytes.len()||bytes[i]==b']'{break;}
    if bytes[i]!=b'{'{return Err("items must contain objects".into());}
    let (mut depth,mut in_str,mut esc_next)=(0i32,false,false); let obj_start=i;
    while i<bytes.len(){ let c=bytes[i] as char;
      if in_str{ if esc_next{esc_next=false;} else if c=='\\'{esc_next=true;}
        else if c=='"'{in_str=false;} }
      else if c=='"'{in_str=true;}
      else if c=='{'{depth+=1;}
      else if c=='}'{depth-=1; if depth==0{i+=1;break;}}
      i+=1; }
    let obj=&arr[obj_start..i];
    let category=field_str(obj,"category");
    items.push(Item{title:field_str(obj,"title"),
      category:if category.is_empty(){"general".into()}else{category},
      status:{let s=field_str(obj,"status");if s.is_empty(){"pending".into()}else{s}},
      weight:field_num(obj,"weight",1.0),days:field_num(obj,"days",0.0) as i64,
      evidence:field_bool(obj,"evidence"),
      severity:{let v=field_num(obj,"severity",1.0) as i64;if v==0{1}else{v}}});
  }
  Ok(Input{age,flag,items})
}
pub fn grafico()->String{
  let r=analyze(&demo_input()).unwrap();
  let h=110+r.categories.len()*56; let mut out=format!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 {h}\" width=\"720\" height=\"{h}\"><rect width=\"720\" height=\"{h}\" rx=\"18\" fill=\"#0b0f17\"/><text x=\"30\" y=\"42\" fill=\"{PALETTE}\" font-family=\"sans-serif\" font-size=\"23\" font-weight=\"bold\">ARA {N} · category scores · demo {}/100</text>\n",r.score);
  for (i,(cat,score)) in r.categories.iter().enumerate(){
    let y=70+i*56; let wdt=(*score as f64*4.2).round() as i64;
    out+=&format!("<text x=\"30\" y=\"{}\" fill=\"#e2e8f0\" font-family=\"sans-serif\" font-size=\"17\">{cat}</text><rect x=\"230\" y=\"{y}\" width=\"420\" height=\"30\" rx=\"9\" fill=\"#1e293b\"/><rect x=\"230\" y=\"{y}\" width=\"{wdt}\" height=\"30\" rx=\"9\" fill=\"{PALETTE}\"/><text x=\"665\" y=\"{}\" fill=\"#e2e8f0\" font-family=\"sans-serif\" font-size=\"17\">{score}</text>\n",y+22,y+22);
  }
  out+"</svg>\n"
}
pub fn note_text(code:&str,lang:&str)->String{ (match (code,lang){
("disclaimer","en")=>"Educational organizer only — not legal advice and not a substitute for a lawyer, public defender, school, union or official body.",
("disclaimer","pt")=>"Organizador educacional apenas — não é aconselhamento jurídico nem substitui advogado, defensoria, escola, sindicato ou órgão oficial.",
("disclaimer","es")=>"Organizador educativo solamente — no es asesoría jurídica ni sustituye a un abogado, defensoría, escuela, sindicato u organismo oficial.",
("age80","en")=>"Age 80+: special priority attention generally applies — confirm locally.",
("age80","pt")=>"80 anos ou mais: em geral há prioridade especial de atendimento — confirme localmente.",
("age80","es")=>"80 años o más: en general hay prioridad especial de atención — confirme localmente.",
("transport65","en")=>"Age 65+: free urban public transport is a common right — check the local card rules.",
("transport65","pt")=>"65 anos ou mais: transporte público urbano gratuito é direito comum — confira as regras locais do cartão.",
("transport65","es")=>"65 años o más: el transporte público urbano gratuito es un derecho común — revise las reglas locales de la tarjeta.",
("child","en")=>"Age bracket: child (under 12 in the Brazilian ECA framing).",
("child","pt")=>"Faixa etária: criança (menos de 12 anos no enquadramento do ECA).",
("child","es")=>"Franja etaria: niño/a (menos de 12 años en el marco del ECA brasileño).",
("adolescent","en")=>"Age bracket: adolescent (12–17 in the Brazilian ECA framing).",
("adolescent","pt")=>"Faixa etária: adolescente (12–17 anos no enquadramento do ECA).",
("adolescent","es")=>"Franja etaria: adolescente (12–17 años en el marco del ECA brasileño).",
("adult_out","en")=>"Age 18+: outside child/adolescent scope — use adult rights channels.",
("adult_out","pt")=>"18 anos ou mais: fora do escopo criança/adolescente — use canais de direitos de adultos.",
("adult_out","es")=>"18 años o más: fuera del alcance niñez/adolescencia — use canales de derechos de adultos.",
("waiting_long","en")=>"A request has waited over 15 days: ask for a written protocol number and deadline.",
("waiting_long","pt")=>"Um pedido espera há mais de 15 dias: peça número de protocolo e prazo por escrito.",
("waiting_long","es")=>"Una solicitud espera hace más de 15 días: pida número de protocolo y plazo por escrito.",
("pattern_repeat","en")=>"Repeated category: treat as a pattern, not isolated incidents, when reporting.",
("pattern_repeat","pt")=>"Categoria repetida: trate como padrão, não incidentes isolados, ao relatar.",
("pattern_repeat","es")=>"Categoría repetida: trátela como patrón, no incidentes aislados, al informar.",
("severity_high","en")=>"High-severity item present: prioritize safety and a trusted adult/professional today.",
("severity_high","pt")=>"Item de alta gravidade presente: priorize segurança e um adulto/profissional de confiança hoje.",
("severity_high","es")=>"Elemento de alta gravedad presente: priorice la seguridad y un adulto/profesional de confianza hoy.",
("retaliation","en")=>"Retaliation risk flagged: keep copies outside work systems and seek union/legal support before reporting.",
("retaliation","pt")=>"Risco de retaliação sinalizado: guarde cópias fora dos sistemas do trabalho e busque apoio sindical/jurídico antes de denunciar.",
("retaliation","es")=>"Riesgo de represalias señalado: guarde copias fuera de los sistemas laborales y busque apoyo sindical/jurídico antes de denunciar.",
("evidence_low","en")=>"Evidence coverage is low: save dates, messages and witness names privately.",
("evidence_low","pt")=>"Cobertura de evidências baixa: guarde datas, mensagens e nomes de testemunhas em privado.",
("evidence_low","es")=>"Cobertura de evidencia baja: guarde fechas, mensajes y nombres de testigos en privado.",
("evidence_good","en")=>"Evidence coverage is good: keep originals unchanged and backed up.",
("evidence_good","pt")=>"Cobertura de evidências boa: mantenha originais inalterados e com backup.",
("evidence_good","es")=>"Cobertura de evidencia buena: mantenga los originales sin cambios y con respaldo.",
_=>code }).to_string() }
