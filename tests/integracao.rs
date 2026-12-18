use ara1543::web::{handle,PAGINA};
use ara1543::*;
#[test] fn demo_score(){let r=analyze(&demo_input()).unwrap();
  assert_eq!(r.score,54);assert_eq!(r.total,6);}
#[test] fn all_done(){let input=Input{age:0,flag:false,items:vec![Item{
  title:"x".into(),category:"a".into(),status:"done".into(),weight:1.0,days:0,
  evidence:true,severity:1}]};
  let r=analyze(&input).unwrap();assert_eq!((r.score,r.level.as_str()),(100,"strong"));}
#[test] fn validation(){assert!(analyze(&Input{age:0,flag:false,items:vec![]}).is_err());
  assert!(parse_input("{\"items\":[{\"title\":\"x\",\"status\":\"nope\"}]}")
    .and_then(|i|analyze(&i)).is_err());}
#[test] fn priorities_disclaimer_waiting(){let r=analyze(&demo_input()).unwrap();
  assert_eq!(r.priorities[0].status,"urgent");
  assert!(r.notes.iter().any(|x|x=="disclaimer"));
  assert!(r.notes.iter().any(|x|x=="waiting_long"));}
#[test] fn grafico_deterministic(){assert_eq!(grafico(),grafico());
  assert!(grafico().contains(PALETTE));}
#[test] fn i18n_page_and_readmes(){
  for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage"]{
    assert!(PAGINA.contains(s),"{s}");}
  for k in ["title", "subtitle", "slogan", "run", "demo", "score", "level", "priorities", "notes", "input", "result", "health", "items", "urgent", "done", "evidence", "disclaimer", "lang", "strong", "progressing", "attention", "urgent_level", "waiting", "category", "note_disclaimer", "note_age80", "note_transport65", "note_child", "note_adolescent", "note_adult_out", "note_waiting_long", "note_pattern_repeat", "note_severity_high", "note_retaliation", "note_evidence_low", "note_evidence_good"]{
    assert!(PAGINA.matches(&format!("\"{k}\":")).count()>=3,"key {k}");}
  for f in ["README.md","README.pt-BR.md","README.es.md"]{
    let t=std::fs::read_to_string(f).unwrap();
    for l in ["README.md","README.pt-BR.md","README.es.md","demo.gif"]{
      assert!(t.contains(l),"{f} {l}");}}}
#[test] fn health_and_demo_handlers(){
  let (code,_,body)=handle("GET","/api/health","");assert_eq!(code,200);
  assert!(body.contains("\"ok\":true"));
  let (code,_,body)=handle("GET","/api/demo","");assert_eq!(code,200);
  assert!(body.contains("\"score\":54"));}
