use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use crate::{Empreendimento, EmpreendimentoError, Result};

/// Trait para leitores de diferentes formatos de arquivo
pub trait EmpreendimentoReader {
    fn ler_arquivo(&self, caminho: &Path) -> Result<Vec<Empreendimento>>;
}

/// Leitor de arquivos JSON
pub struct JsonReader;

impl EmpreendimentoReader for JsonReader {
    fn ler_arquivo(&self, caminho: &Path) -> Result<Vec<Empreendimento>> {
        let arquivo = File::open(caminho)?;
        let reader = BufReader::new(arquivo);
        let empreendimentos: Vec<Empreendimento> = serde_json::from_reader(reader)?;
        Ok(empreendimentos)
    }
}

/// Leitor de arquivos CSV
pub struct CsvReader;

impl EmpreendimentoReader for CsvReader {
    fn ler_arquivo(&self, caminho: &Path) -> Result<Vec<Empreendimento>> {
        let arquivo = File::open(caminho)?;
        let mut reader = csv::Reader::from_reader(arquivo);
        let mut empreendimentos = Vec::new();
        
        for resultado in reader.deserialize() {
            let empreendimento: Empreendimento = resultado?;
            empreendimentos.push(empreendimento);
        }
        
        Ok(empreendimentos)
    }
}

/// Leitor de arquivos XML
pub struct XmlReader;

impl EmpreendimentoReader for XmlReader {
    fn ler_arquivo(&self, caminho: &Path) -> Result<Vec<Empreendimento>> {
        let conteudo = std::fs::read_to_string(caminho)?;
        
        // Para XML, vamos usar uma estrutura wrapper
        #[derive(serde::Deserialize)]
        struct EmpreendimentosXml {
            empreendimento: Vec<Empreendimento>,
        }
        
        let empreendimentos_xml: EmpreendimentosXml = quick_xml::de::from_str(&conteudo)?;
        Ok(empreendimentos_xml.empreendimento)
    }
}

/// Factory para criar leitores baseado na extensão do arquivo
pub struct ReaderFactory;

impl ReaderFactory {
    pub fn criar_reader(caminho: &Path) -> Result<Box<dyn EmpreendimentoReader>> {
        let extensao = caminho
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| EmpreendimentoError::FormatoNaoSuportado("Extensão não encontrada".to_string()))?;

        match extensao.to_lowercase().as_str() {
            "json" => Ok(Box::new(JsonReader)),
            "csv" => Ok(Box::new(CsvReader)),
            "xml" => Ok(Box::new(XmlReader)),
            _ => Err(EmpreendimentoError::FormatoNaoSuportado(format!(
                "Formato '{}' não suportado", extensao
            ))),
        }
    }
}

/// Função utilitária para ler empreendimentos de qualquer formato suportado
pub fn ler_empreendimentos<P: AsRef<Path>>(caminho: P) -> Result<Vec<Empreendimento>> {
    let caminho = caminho.as_ref();
    
    if !caminho.exists() {
        return Err(EmpreendimentoError::ArquivoNaoEncontrado(
            caminho.to_string_lossy().to_string()
        ));
    }
    
    let reader = ReaderFactory::criar_reader(caminho)?;
    reader.ler_arquivo(caminho)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_json_reader() -> Result<()> {
        let json_content = r#"[
            {
                "construtora": "Construtora A",
                "cidade": "São Paulo",
                "area-do-terreno": 1000.0,
                "numero-de-torres": 2,
                "altura-da-torre": 25.0,
                "area-da-torre": 300.0,
                "area-de-lazer": 150.0
            }
        ]"#;

        let mut temp_file = NamedTempFile::new()?;
        temp_file.write_all(json_content.as_bytes())?;
        
        let reader = JsonReader;
        let empreendimentos = reader.ler_arquivo(temp_file.path())?;
        
        assert_eq!(empreendimentos.len(), 1);
        assert_eq!(empreendimentos[0].construtora, "Construtora A");
        
        Ok(())
    }

    #[test]
    fn test_csv_reader() -> Result<()> {
        let csv_content = "construtora,cidade,area-do-terreno,numero-de-torres,altura-da-torre,area-da-torre,area-de-lazer\nConstrutora B,Rio de Janeiro,1200.0,1,20.0,400.0,";

        let mut temp_file = NamedTempFile::with_suffix(".csv")?;
        temp_file.write_all(csv_content.as_bytes())?;
        
        let reader = CsvReader;
        let empreendimentos = reader.ler_arquivo(temp_file.path())?;
        
        assert_eq!(empreendimentos.len(), 1);
        assert_eq!(empreendimentos[0].construtora, "Construtora B");
        assert_eq!(empreendimentos[0].cidade, "Rio de Janeiro");
        
        Ok(())
    }

    #[test]
    fn test_reader_factory() -> Result<()> {
        let json_path = Path::new("test.json");
        let reader = ReaderFactory::criar_reader(json_path)?;
        
        // Verifica se o tipo correto foi criado (não podemos testar diretamente o tipo)
        // mas podemos verificar se não houve erro
        assert!(reader.as_ref() as *const _ != std::ptr::null());
        
        Ok(())
    }

    #[test]
    fn test_formato_nao_suportado() {
        let path = Path::new("test.txt");
        let resultado = ReaderFactory::criar_reader(path);
        
        assert!(matches!(resultado, Err(EmpreendimentoError::FormatoNaoSuportado(_))));
    }
}
