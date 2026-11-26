#!/usr/bin/env bash
# Publica o UTSim Produto pelo launcher, como produto próprio (`produto`): monta a
# pasta do programa, cifra, assina e grava o pacote e o manifesto na pasta de publicação (local). Não envia nada à internet: depois, 'utsim-publicar github' sobe o pacote e o
# manifesto para o GitHub. O launcher já instalado passa a mostrar o produto; ele não precisa mudar.
#
# Uso: bash scripts/publicar-produto.sh <pasta_de_publicação> [canal] [versão]
#   canal   padrão: estavel (o launcher 0.4.0 mostra todos; o canal só conta para launchers antigos)
#   versão  padrão: a de crates/utsim-produto-app/Cargo.toml (versão própria, tag prod-v<versão>)
#
# Antes: cargo build --release -p utsim-produto-app -p utsim-publicar
# Notas da versão: a seção "## [prod-<versão>]" do CHANGELOG.md, se existir; senão, os itens
# da seção "## [Não lançado]" que citam o UTSim Produto (ou o nome antigo, UTSim
# Desenvolvimento de Produto).

set -eu

cd "$(dirname "$0")/.." || exit 1

[ $# -ge 1 ] || { echo "uso: $0 <pasta_de_publicação> [canal] [versão]" >&2; exit 2; }
SAIDA=$1
CANAL=${2:-estavel}
VERSAO=${3:-$(awk -F'"' '/^version = /{print $2; exit}' crates/utsim-produto-app/Cargo.toml)}
VERSAO=${VERSAO#prod-}
VERSAO=${VERSAO#v}

PUBLICAR=target/release/utsim-publicar
[ -x "$PUBLICAR" ] || PUBLICAR=target/release/utsim-publicar.exe
[ -x "$PUBLICAR" ] || { echo "erro: rode antes cargo build --release -p utsim-publicar" >&2; exit 1; }

case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) PLATAFORMA=windows-x64; NOME=utsim-produto.exe ;;
    Linux) PLATAFORMA=linux-x64; NOME=utsim-produto ;;
    *) echo "erro: plataforma não suportada" >&2; exit 1 ;;
esac
BIN=target/release/$NOME
[ -f "$BIN" ] || { echo "erro: $BIN não encontrado; rode antes cargo build --release -p utsim-produto-app" >&2; exit 1; }

PASTA=$(mktemp -d)
trap 'rm -rf "$PASTA"' EXIT
mkdir -p "$PASTA/produto/bin" "$PASTA/produto/manual"
cp "$BIN" "$PASTA/produto/bin/"
cp docs/manual/src/produto-app.md "$PASTA/produto/manual/"

if grep -q "^## \[prod-$VERSAO\]" CHANGELOG.md; then
    bash scripts/notas-versao.sh "prod-$VERSAO" > "$PASTA/notas.md"
else
    awk '/^## \[/ { n++ } n == 1 && /^- / && /UTSim (Produto|Desenvolvimento de Produto)/ { print }' CHANGELOG.md > "$PASTA/notas.md"
fi
[ -s "$PASTA/notas.md" ] || echo "(sem notas)" > "$PASTA/notas.md"

"$PUBLICAR" publicar \
    --saida "$SAIDA" \
    --produto produto \
    --nome "UTSim Produto" \
    --descricao "Desenvolvimento de produto da família UTSim" \
    --subtitulo "Desenvolvimento de produto" \
    --autor "UTSim" \
    --cor "#D9467A" \
    --icone assets/icone/familia/produto_256.png \
    --versao "$VERSAO" \
    --canal "$CANAL" \
    --plataforma "$PLATAFORMA" \
    --pasta "$PASTA/produto" \
    --executavel "bin/$NOME" \
    --notas "$PASTA/notas.md"
