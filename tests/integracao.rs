
use ara2095::nucleo::*;
use ara2095::web::route;
fn spec(material:&str,crack:f64,dose:f64,hum:f64,temp:f64,cycles:f64)->Specimen{Specimen{name:"t".into(),material:material.into(),crack_mm:crack,dose_pct:dose,humidity_pct:hum,temp_c:temp,cycles}}
#[test] fn optimum_beats_harsh(){assert!(evaluate(&spec("concrete",0.3,3.0,78.0,22.0,1.0)).score>evaluate(&spec("concrete",1.2,0.5,35.0,38.0,8.0)).score);}
#[test] fn polymer_base_higher(){assert!(base_rate("polymer")>base_rate("asphalt"));}
#[test] fn healed_plus_remaining(){let r=evaluate(&spec("coating",0.6,2.0,70.0,22.0,1.0));assert!((r.healed_mm+r.remaining_mm-0.6).abs()<1e-9);}
#[test] fn dose_saturates(){let a=evaluate(&spec("concrete",0.3,1.0,78.0,22.0,1.0)).score;let b=evaluate(&spec("concrete",0.3,4.0,78.0,22.0,1.0)).score;let c=evaluate(&spec("concrete",0.3,12.0,78.0,22.0,1.0)).score;assert!(b>a&&c-b<b-a);}
#[test] fn cycles_fatigue(){assert!(evaluate(&spec("concrete",0.3,3.0,78.0,22.0,1.0)).score>evaluate(&spec("concrete",0.3,3.0,78.0,22.0,9.0)).score);}
#[test] fn grades(){assert_eq!(grade(80.0),"A");assert_eq!(grade(10.0),"E");}
#[test] fn recommendations_flags(){let r=evaluate(&spec("asphalt",1.4,0.5,40.0,40.0,7.0));for c in ["wide","dry","hot","cycles","dose"]{assert!(r.recommendations.contains(&c.to_string()),"{}",c);}}
#[test] fn demo_deterministic(){assert_eq!(demo_json(),demo_json());assert!(demo_json().contains("Bridge deck"));}
#[test] fn grafico_deterministic(){assert_eq!(ara2095::grafico::svg(),ara2095::grafico::svg());assert!(ara2095::grafico::svg().contains("#34d399"));}
#[test] fn health_route(){let (c,_,b)=route("GET","/api/health","");assert_eq!(c,200);assert!(b.contains("\"porta\":20950"));}
#[test] fn evaluate_route(){let (c,_,b)=route("POST","/api/evaluate","{\"material\":\"polymer\",\"crackMm\":0.2,\"dosePct\":4,\"humidityPct\":75,\"tempC\":22,\"cycles\":1}");assert_eq!(c,200);assert!(b.contains("\"score\""));}
#[test] fn page_trilingual(){let (_,_,b)=route("GET","/","");for s in ["\"en\":","\"pt\":","\"es\":","localStorage","data-lang=\"pt\"","ara2095-lang"]{assert!(b.contains(s),"{}",s);}
  // same key count per dictionary chunk is enforced at generation; spot-check keys in all three
  for k in ["\"run\":","\"recs\":","\"m_efficiency\":","\"r_wide\":"]{assert_eq!(b.matches(k).count(),3,"{}",k);}}
#[test] fn readmes_linked(){let root=env!("CARGO_MANIFEST_DIR");for f in ["README.md","README.pt-BR.md","README.es.md"]{let t=std::fs::read_to_string(format!("{}/{}",root,f)).unwrap();assert!(t.contains("README.pt-BR.md")&&t.contains("README.es.md"),"{}",f);}}
#[test] fn unknown_404(){assert_eq!(route("GET","/nope","").0,404);}
