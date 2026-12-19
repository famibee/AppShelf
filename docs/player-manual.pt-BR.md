<!-- languages -->
[日本語](player-manual.md) | [English](player-manual.en.md) | [Español](player-manual.es.md) | [简体中文](player-manual.zh-Hans.md) | [繁體中文](player-manual.zh-Hant.md) | [العربية](player-manual.ar.md) | [हिन्दी](player-manual.hi.md) | [한국어](player-manual.ko.md) | [Français](player-manual.fr.md) | **Português (Brasil)**

# Como usar o launcher de jogos

> Traduzido do [original em japonês](player-manual.md). É uma tradução preliminar, sem revisão de um falante nativo. Em caso de erro, vale o original em japonês.

Esta página é comum aos launchers de todos os círculos.

O launcher é um aplicativo que inicia seus jogos e busca as atualizações deles. Ele é feito para cada círculo (criador) e mostra os jogos desse círculo.
Para saber como jogar, consulte o guia dentro de cada jogo.

## Como abrir

- **mac**: abra o dmg distribuído, arraste o launcher para "Aplicativos" e inicie-o.
  Na primeira vez aparecerá "... não foi aberto" (porque o aplicativo não é autenticado pela Apple).
  Abra "Ajustes do Sistema" → "Privacidade e Segurança" e clique em "Abrir Mesmo Assim", perto da parte de baixo.
  A partir da segunda vez, isso não aparece.
- **Windows**: extraia o zip distribuído, mantenha os dois arquivos (`xxx.exe` e `xxx.shelf-config.json`) **na mesma pasta** e dê um clique duplo no exe.
  Não execute diretamente de dentro do zip (ele não consegue ler o arquivo de configurações e não inicia). Se você renomear o exe, dê o mesmo nome ao arquivo de configurações.

Atualização do próprio launcher: se o círculo configurou, o launcher procura uma versão nova de si mesmo a cada inicialização, atualiza-se automaticamente e reinicia.
Se falhar, o motivo aparece na tela (você pode continuar usando o launcher).

Você pode mudar o idioma da tela em "Idioma", no alto. Por padrão, ele segue o idioma do sistema.

## Como ler a tela

Ao iniciar, os jogos do círculo aparecem como cartões. Os já instalados ficam em cima e os demais embaixo.
"Verificar atualizações", no alto, busca de novo as informações mais recentes.
Quando não consegue se conectar, mostra as informações da vez anterior. Se "Verificar atualizações" ou "Tentar novamente" falhar, o motivo é mostrado.

No alto de cada cartão há uma versão. "1.2.0 → 1.3.0" significa "sua versão → a versão mais recente", "v1.3.0" é a sua versão e "Mais recente: 1.3.0" é a versão distribuída.

O status abaixo da descrição significa o seguinte.

| Exibição | Significado | O que você pode fazer |
|---|---|---|
| ✓ Atualizado | A versão mais recente está instalada | "Iniciar" |
| Atualização disponível | Existe uma versão mais nova | "Atualizar", "Iniciar" |
| Atualização disponível (migração) | Há uma atualização que troca para a versão adequada ao seu ambiente (tipo de CPU) | "Atualizar", "Iniciar" |
| Sem atualização para este sistema | Ainda não há versão mais nova para o seu sistema operacional | "Iniciar" |
| Confirmação necessária | Está instalado, mas não foi possível verificar automaticamente que é uma versão original | "Iniciar" / "Selecionar o instalador original" (abaixo) / abrir a página de compra / "Saiba mais" |
| Não foi possível verificar a versão completa | Está instalada uma versão que não pode ser confirmada como completa, como uma de teste | abrir a página de compra / "Saiba mais" (esta página) / "Iniciar" |
| Distribuição apenas em eventos | O jogo é distribuído somente em eventos | – |
| Não foi possível verificar | Não foi possível obter as informações mais recentes | "Tentar novamente" (e "Iniciar" se estiver instalado) |
| Sem informações de distribuição | As informações mais recentes não listam este jogo | "Iniciar" se estiver instalado |
| (nada) | Ainda não instalado | Abrir o site de distribuição |

## Como atualizar

1. Clique em "Atualizar". O andamento do download aparece no cartão. Para interromper, clique em "Cancelar".
2. O arquivo baixado é conferido com o valor registrado pelo distribuidor antes de ser usado. Se não conferir, não é executado.
3. Se a instalação for automática, está pronto. Se não for, o arquivo baixado é aberto. Siga as instruções que aparecerem.

No Windows, se o instalador não aparecer, ou aparecer "Acesso negado", o software de segurança pode ter bloqueado.
No Avast, adicione a pasta de download `%LOCALAPPDATA%\com.famibee.appshelf\downloads` em "Configurações" → "Geral" → "Exceções" e clique em "Atualizar" novamente.
Ao adicionar a pasta, uma tela vermelha pode avisar "Esta exceção é muito ampla". Não se assuste: o aviso aparece porque você está indicando uma pasta inteira, e não um arquivo.
Confirme que o nome da pasta é o mesmo de cima antes de continuar.
Pastas nas exceções não são verificadas, então remova-a das exceções quando a atualização terminar.
Registrar uma exceção é decisão e responsabilidade suas. O autor do gerador de launchers não se responsabiliza por danos causados pelo registro de uma exceção ou pelo uso do launcher.

Quando vários jogos podem ser atualizados, "Atualizar N jogos", no alto, atualiza um após o outro.
Se você clicar em "Atualizar" em outro jogo durante uma atualização, aparece "Aguardando…" e ela começa quando a anterior terminar. Você também pode "Cancelar" enquanto espera.

Se aparecer "Falha no download", a causa está no distribuidor (por exemplo, o arquivo não está disponível) ou é um problema de rede.
Aguarde um pouco e clique em "Atualizar" novamente. Se persistir, avise por "Relatar um problema", na parte de baixo da tela.

## Quando aparece "Confirmação necessária"

Aparece quando o aplicativo não consegue confirmar automaticamente, pelo conteúdo, que é uma versão original, por exemplo em versões antigas.
Clique em "Selecionar o instalador original" e escolha o instalador que você usou na compra (.dmg no mac, .exe no Windows).
Se coincidir com uma versão original anterior, aparecerá "Verificado. Atualizar para a versão mais recente?". Clique em "Atualizar" para baixar e instalar a versão mais recente.
Se não foi possível obter as informações da versão mais recente, ou não há distribuição para o seu sistema operacional, isso é informado.
Se não coincidir, use o botão da loja ou "Saiba mais".

O resultado não é salvo. Se você clicar em "Cancelar", selecione o instalador de novo.

## Quando aparece "Não foi possível verificar a versão completa"

Está instalada uma versão que não pode ser confirmada como completa, como uma de teste. Obtenha a versão completa pelo botão da loja.

## Se precisar de ajuda

Na parte de baixo da tela ficam o site oficial do círculo, o local para relatar problemas e o contato. Envie para lá as dúvidas sobre os jogos e a distribuição.
