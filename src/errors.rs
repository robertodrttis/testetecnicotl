use thiserror::Error;

#[derive(Error, Debug)]
pub enum EmpreendimentoError {
    #[error("Erro de I/O: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Erro de parsing JSON: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Erro de parsing CSV: {0}")]
    Csv(#[from] csv::Error),
    
    #[error("Erro de parsing XML: {0}")]
    Xml(#[from] quick_xml::Error),
    
    #[error("Formato de arquivo não suportado: {0}")]
    FormatoNaoSuportado(String),
    
    #[error("Arquivo não encontrado: {0}")]
    ArquivoNaoEncontrado(String),
    
    #[error("Erro de validação: {0}")]
    Validacao(String),
}

pub type Result<T> = std::result::Result<T, EmpreendimentoError>;
