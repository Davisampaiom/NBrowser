# Nexus Browser (protótipo portátil)

Nexus Browser é um shell desktop em Rust que mantém configurações, favoritos e perfil Chromium dentro da própria pasta do projeto.

## Importante: o que esta versão faz

- Interface minimalista em Rust/egui.
- Abre páginas em janelas Chromium no modo app.
- Usa um perfil separado em `data/profile`.
- Permite selecionar uma pasta de extensão descompactada e passá-la ao Chromium com `--load-extension`.
- Importa favoritos de arquivos HTML exportados pelo Brave ou Edge.
- Pode abrir a página de configurações de senhas do Chromium para importar um CSV manualmente.

## Limitações conhecidas desta primeira versão

Esta é uma **versão inicial/protótipo**, não um navegador integrado completo:
- O conteúdo web é renderizado em uma janela Chromium separada, não dentro da janela Rust.
- As abas mostradas no shell são atalhos/controle de sessões; não são abas nativas incorporadas.
- O histórico não é importado nesta versão.
- Senhas não são copiadas automaticamente. Para segurança, exporte/importa-as pelo gerenciador de senhas do navegador e apague o CSV depois.
- Extensões dependem da compatibilidade da versão Chromium e podem exigir instalação/configuração manual. O carregamento por `--load-extension` é destinado a extensões descompactadas; não garante todas as APIs ou extensões específicas do Brave.
- Chrome for Testing é distribuído oficialmente para testes e não deve ser confundido com uma distribuição de navegador de consumo com atualização automática. Atualizações devem ser feitas manualmente.

## Requisitos para compilar no Windows 10/11

1. Instale Rust pelo https://rustup.rs/
2. Durante a instalação, aceite o toolchain MSVC.
3. Instale Visual Studio Build Tools 2022 com o workload **Desktop development with C++**.
4. Abra o terminal na pasta do projeto.

## Preparar o Chromium portátil

Execute no PowerShell:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\\scripts\\download-browser.ps1
```

O script baixa o pacote oficial Chrome for Testing Stable win64 e extrai em `browser\\`. O tamanho do download é elevado.

## Compilar e executar

```powershell
cargo run
```

Ou compile a versão otimizada:

```powershell
cargo build --release
```

O executável ficará em `target\\release\\nexus-browser.exe`.

Para preparar uma pasta de distribuição:

```bat
scripts\\build-release.bat
```

Copie a pasta `dist` inteira para um pendrive. Não copie apenas o `.exe`: a pasta `browser` contém o mecanismo Chromium.

## Importar favoritos do Brave/Edge

- Brave: Menu > Favoritos > Gerenciador de favoritos > menu > Exportar favoritos.
- Edge: Favoritos > Mais opções > Exportar favoritos.
- No Nexus: clique em `★` > `Importar favoritos HTML do Brave/Edge`.

## Importar senhas (manual e seguro)

1. No Brave/Edge, abra o gerenciador de senhas e use a opção de exportar senhas para CSV.
2. No Nexus, abra Configurações > `Abrir gerenciador de senhas do Chromium`.
3. Use a opção de importar senhas, se disponível na versão Chromium.
4. Apague o CSV imediatamente após a importação. Ele contém senhas em texto puro.

A importação de senhas pode depender de uma flag/versão do Chromium. O Nexus não lê nem descriptografa o cofre protegido do Brave/Edge.

## Extensões

1. Obtenha a extensão como pasta descompactada, por exemplo pelo modo de desenvolvedor do navegador.
2. Em Configurações, informe o caminho da pasta da extensão.
3. Salve e abra uma nova janela Nexus.

A disponibilidade depende do suporte do Chromium à extensão. Não há login/sincronização Brave Sync nesta versão.

## Estrutura portátil

```text
NexusBrowser/
  browser/             # Chromium portátil
  data/
    profile/           # cookies, extensões, sessões e dados do perfil
    settings.json
    bookmarks.json
  src/
  scripts/
  Cargo.toml
```

## Privacidade

O perfil do Nexus é separado dos perfis instalados. A importação não altera os dados do Brave ou Edge. Senhas exportadas para CSV ficam desprotegidas; mantenha o arquivo em local seguro e apague-o após o uso.

## Próximas etapas recomendadas

Para chegar a um navegador realmente integrado, a próxima etapa é substituir o modo de janelas externas por uma integração CEF (Chromium Embedded Framework) em Rust, implementar abas reais, histórico local e gerenciamento nativo de extensões. Isso aumenta bastante a complexidade e o tamanho do pacote.
