# Sistema de Validação de Empreendimentos

Um sistema robusto e flexível para validação de regras de negócio para empreendimentos imobiliários, implementado em Rust.

## 📋 Características

- **Múltiplos formatos**: Suporte para JSON, CSV e XML
- **Regras flexíveis**: Sistema modular que permite regras específicas por cidade e construtora
- **Extensível**: Fácil adição de novas regras de negócio
- **Testado**: Cobertura completa de testes unitários
- **Performance**: Implementado em Rust para máxima eficiência

## 🏗️ Estrutura do Projeto

```
sistema_empreendimentos/
├── src/
│   ├── lib.rs          # Módulo principal
│   ├── main.rs         # Programa de demonstração
│   ├── models.rs       # Estruturas de dados
│   ├── readers.rs      # Leitores de arquivos
│   ├── rules.rs        # Regras de validação
│   ├── validators.rs   # Sistema de validação
│   └── errors.rs       # Tratamento de erros
├── exemplos/
│   ├── empreendimentos.json
│   └── empreendimentos.csv
├── Cargo.toml
└── README.md
```

## 🚀 Como Usar

### Instalação

```bash
# Clone o repositório
git clone <repository-url>
cd sistema_empreendimentos

# Compile o projeto
cargo build

# Execute os testes
cargo test

# Execute o programa de demonstração
cargo run
```

### Exemplo Básico

```rust
use sistema_empreendimentos::{
    ler_empreendimentos, ValidadorBuilder
};

fn main() -> anyhow::Result<()> {
    // Lê empreendimentos de um arquivo
    let empreendimentos = ler_empreendimentos("exemplos/empreendimentos.json")?;
    
    // Cria validador com regras padrão
    let validador = ValidadorBuilder::novo()
        .com_regras_padrao()
        .build();
    
    // Valida todos os empreendimentos
    let resultados = validador.validar_lista(&empreendimentos);
    
    for resultado in resultados {
        println!("Empreendimento: {} - {}", 
            resultado.empreendimento.construtora,
            if resultado.valido { "✅ VÁLIDO" } else { "❌ INVÁLIDO" }
        );
        
        for erro in resultado.erros {
            println!("  - {}", erro);
        }
    }
    
    Ok(())
}
```

## 📊 Regras de Negócio

### Regras Padrão

1. **Altura das Torres**: Torres devem ter menos de 30m de altura
2. **Área das Torres**: Área total das torres deve ser inferior a 80% da área do terreno
3. **Área de Lazer**: Para múltiplas torres, deve existir área de lazer com pelo menos 10% da área do terreno

### Regras Específicas por Cidade

#### Rio de Janeiro
- Aplica apenas regras 1 e 2

#### São Paulo
- Aplica regras 2 e 3

#### Boituva
- Máximo de 5 torres no terreno

#### Guaratinguetá
- Altura limitada por número de torres:
  - 1-2 torres: máximo 25m
  - 3 torres: máximo 20m
  - 4+ torres: máximo 15m

### Regras Específicas por Construtora

#### Construtora Alpha
- Área de lazer obrigatória para todos os empreendimentos (mínimo 10% do terreno)

## 📁 Formatos de Arquivo Suportados

### JSON
```json
[
  {
    "construtora": "Construtora A",
    "cidade": "São Paulo",
    "area-do-terreno": 1000.0,
    "numero-de-torres": 2,
    "altura-da-torre": 25.0,
    "area-da-torre": 300.0,
    "area-de-lazer": 150.0
  }
]
```

### CSV
```csv
construtora,cidade,area-do-terreno,numero-de-torres,altura-da-torre,area-da-torre,area-de-lazer
Construtora A,São Paulo,1000.0,2,25.0,300.0,150.0
```

### XML
```xml
<empreendimentos>
  <empreendimento>
    <construtora>Construtora A</construtora>
    <cidade>São Paulo</cidade>
    <area-do-terreno>1000.0</area-do-terreno>
    <numero-de-torres>2</numero-de-torres>
    <altura-da-torre>25.0</altura-da-torre>
    <area-da-torre>300.0</area-da-torre>
    <area-de-lazer>150.0</area-de-lazer>
  </empreendimento>
</empreendimentos>
```

## 🔧 API Principal

### Estruturas

#### `Empreendimento`
```rust
pub struct Empreendimento {
    pub construtora: String,
    pub cidade: String,
    pub area_do_terreno: f64,
    pub numero_de_torres: u32,
    pub altura_da_torre: f64,
    pub area_da_torre: f64,
    pub area_de_lazer: Option<f64>,
}
```

#### `ResultadoValidacao`
```rust
pub struct ResultadoValidacao {
    pub empreendimento: Empreendimento,
    pub valido: bool,
    pub erros: Vec<String>,
}
```

### Traits

#### `Regra`
```rust
pub trait Regra {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String>;
    fn nome(&self) -> &str;
}
```

### Funções Principais

#### `ler_empreendimentos`
```rust
pub fn ler_empreendimentos<P: AsRef<Path>>(caminho: P) -> Result<Vec<Empreendimento>>
```

#### `criar_validador_completo`
```rust
pub fn criar_validador_completo() -> ValidadorEmpreendimentos
```

## 🎯 Extensibilidade

### Adicionando Novas Regras

```rust
use sistema_empreendimentos::{Regra, Empreendimento};

struct MinhaNovaRegra {
    parametro: f64,
}

impl Regra for MinhaNovaRegra {
    fn validar(&self, empreendimento: &Empreendimento) -> Vec<String> {
        let mut erros = Vec::new();
        
        // Sua lógica de validação aqui
        if empreendimento.area_do_terreno < self.parametro {
            erros.push("Terreno muito pequeno".to_string());
        }
        
        erros
    }

    fn nome(&self) -> &str {
        "Minha Nova Regra"
    }
}
```

### Configurando Validador Customizado

```rust
let mut validador = ValidadorEmpreendimentos::novo();

// Adicionar regra padrão
validador.adicionar_regra_padrao(Box::new(MinhaNovaRegra { parametro: 500.0 }));

// Adicionar regra por cidade
validador.adicionar_regra_cidade(
    "Campinas".to_string(),
    Box::new(MinhaNovaRegra { parametro: 800.0 })
);

// Adicionar regra por construtora
validador.adicionar_regra_construtora(
    "Construtora Beta".to_string(),
    Box::new(MinhaNovaRegra { parametro: 1000.0 })
);
```

## 🧪 Testes

O projeto inclui testes unitários abrangentes para todas as funcionalidades:

```bash
# Executar todos os testes
cargo test

# Executar testes com saída detalhada
cargo test -- --nocapture

# Executar testes específicos
cargo test test_regra_altura_torre
```

### Cobertura de Testes

- ✅ Estruturas de dados (`models.rs`)
- ✅ Leitura de arquivos (`readers.rs`)
- ✅ Regras de validação (`rules.rs`)
- ✅ Sistema de validação (`validators.rs`)
- ✅ Tratamento de erros (`errors.rs`)

## 📈 Performance

- **Leitura eficiente**: Streaming de arquivos grandes
- **Validação paralela**: Processamento otimizado de múltiplos empreendimentos
- **Memory-safe**: Gerenciamento automático de memória do Rust
- **Zero-copy**: Minimização de alocações desnecessárias

## 🛠️ Dependências

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
csv = "1.3"
quick-xml = { version = "0.31", features = ["serialize"] }
thiserror = "1.0"
anyhow = "1.0"

[dev-dependencies]
tempfile = "3.8"
```

## 📝 Exemplos de Uso

### Validação Simples
```bash
cargo run
```

### Testando Arquivo Específico
```rust
let empreendimentos = ler_empreendimentos("meu_arquivo.json")?;
let validador = criar_validador_completo();
let resultados = validador.validar_lista(&empreendimentos);
```

## 🤝 Contribuindo

1. Fork o projeto
2. Crie uma branch para sua feature (`git checkout -b feature/AmazingFeature`)
3. Commit suas mudanças (`git commit -m 'Add some AmazingFeature'`)
4. Push para a branch (`git push origin feature/AmazingFeature`)
5. Abra um Pull Request

## 📄 Licença

Este projeto está licenciado sob a Licença MIT - veja o arquivo [LICENSE](LICENSE) para detalhes.

## 🏆 Qualidades do Sistema

### Arquitetura
- **Modular**: Separação clara de responsabilidades
- **SOLID**: Princípios de design aplicados
- **DRY**: Código reutilizável e sem duplicação
- **Testável**: Design que facilita testes unitários

### Qualidade de Código
- **Type Safety**: Sistema de tipos forte do Rust
- **Error Handling**: Tratamento robusto de erros
- **Documentation**: Código bem documentado
- **Best Practices**: Seguindo convenções do Rust

### Funcionalidades
- **Flexível**: Suporte a regras dinâmicas
- **Extensível**: Fácil adição de novas funcionalidades
- **Performante**: Otimizado para velocidade
- **Confiável**: Testes abrangentes garantem qualidade
