# OnboardCore

O OnboardCore reúne os periféricos do seu PC em um painel para **Windows 10 e 11 (64 bits)**. Mouses, teclados, controles, headsets e mesas digitalizadoras de qualquer marca aparecem no mesmo lugar: dá para conferir baterias, ajustar o mouse e controlar o áudio sem abrir vários programas. Para ver quanta bateria resta, basta passar o mouse sobre o ícone OC ao lado do relógio.

> **Projeto independente.** O OnboardCore não é afiliado, patrocinado nem endossado por nenhum fabricante de periféricos. Veja [Marcas e avisos legais](#marcas-e-avisos-legais).

## Como começar

1. Baixe **OnboardCore-0.2.0-beta-Windows-x64.zip** em [Releases](../../releases). Se já usa uma versão anterior, encerre-a pelo menu do ícone OC.
2. Extraia o ZIP inteiro em uma pasta nova e abra **onboardcore-daemon.exe**.
3. Conecte um periférico e abra **Todos**. Para acompanhar só os dispositivos que informam bateria, escolha **Com bateria** ou abra o mini-painel pelo ícone OC.

Em **Preferências**, você pode escolher o limite do aviso de bateria baixa e mostrar dispositivos offline. Fechar a janela deixa o hub rodando em segundo plano. Para sair, use o menu do ícone OC.

A interface usa o WebView2. Em instalações do Windows que ainda precisam desse componente, instale o [runtime Evergreen x64 da Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/). Os executáveis do OnboardCore nesta beta ainda não têm assinatura de editor, então o Windows pode exibir um aviso ao abri-los.

## Compatibilidade

O OnboardCore funciona com qualquer periférico que o Windows reconheça. Ele trabalha em dois níveis:

- **Recursos gerais**, disponíveis para todos os dispositivos: inventário, status de conexão, ajustes do Windows e bateria quando o próprio Windows informa a carga.
- **Recursos avançados**, como DPI, polling rate, perfis na memória interna e leitura de bateria direto do aparelho. Eles dependem do protocolo de comunicação de cada fabricante, e a lista de protocolos suportados cresce a cada versão.

Se o seu periférico só mostra os recursos gerais, ele ainda funciona normalmente no painel. Para pedir suporte avançado a um modelo, [abra uma issue](../../issues) com as informações descritas em [Relatar problemas](#relatar-problemas).

### Mouses

Em **Ponteiro e botões**, você pode mudar a velocidade do cursor e atribuir ações aos botões laterais que o Windows reconhece como Voltar e Avançar. Esses ajustes valem para todos os mouses do PC. A velocidade fica salva no Windows. As atribuições funcionam enquanto o hub está rodando, e alguns jogos que leem a entrada diretamente podem ignorá-las.

O **DPI** é a sensibilidade do sensor do próprio mouse. Alterá-lo, mudar a frequência de envio de dados (*polling rate*) ou gravar um perfil na memória do mouse exige que o protocolo do modelo seja suportado. Quando o OnboardCore consegue identificar a unidade, os ajustes que ela oferece ficam disponíveis no painel, como estágios de DPI, DPI separado por eixo, polling rate e atribuições de botões. Para alguns modelos, o painel também oferece um atalho para o configurador oficial do fabricante, que requer internet.

### Controles

Controles reconhecidos pelo Windows aparecem no inventário. Para o DualShock 4, o painel mostra a carga aproximada por USB e também por Bluetooth quando o controle envia o relatório completo, e oferece um modo Xbox 360 experimental para jogos que exigem XInput.

### Áudio

Abra **Áudio**, escolha a saída pelo nome e ajuste o volume ou silencie a reprodução. Isso funciona com headsets e caixas de som USB, Bluetooth e analógicos. Headsets Bluetooth que informam a bateria ao Windows também mostram a porcentagem no painel.

### Teclados

Teclados aparecem no inventário quando reconhecidos pelo Windows. Ajustes de iluminação, ponto de atuação e Rapid Trigger para teclados magnéticos ainda estão em desenvolvimento.

## Usar um DualShock 4 como controle de Xbox 360

Conecte o controle com um cabo USB de dados e escolha **Modo Xbox 360 → Ativar modo Xbox**. Se o Windows precisar do driver virtual, execute **Extras/ViGEmBus_1.22.0.exe**, incluído no ZIP, e ative o modo novamente. Essa integração usa o ViGEmBus e dispensa programas adicionais de mapeamento.

Ative o modo antes de iniciar o jogo e mantenha a janela principal do hub aberta. Para conferir os comandos, pressione **Win + R**, digite **joy.cpl** e abra as propriedades do controle Xbox 360. Analógicos, gatilhos, direcional e botões são traduzidos. Vibração, giroscópio e touchpad ficam fora desta beta. Se o jogo detectar comandos em dobro, selecione o controle virtual nas opções do jogo, quando disponíveis.

## Ajustar a área de uma mesa digitalizadora

O ajuste de área usa o **OpenTabletDriver 0.6.7**. O driver e o runtime .NET necessário já vêm no ZIP. Se o OpenTabletDriver já estiver rodando, o hub usa essa sessão.

Conecte a mesa, abra **Área da mesa** e anote os valores atuais. Você pode mudar largura, altura, centro e rotação. Para experimentar, reduza a largura em 1 mm, aplique e mova a caneta entre os cantos da área. A mudança vale para o perfil absoluto em uso. Se o OnboardCore iniciou o driver, mantenha a janela principal aberta enquanto joga.

Em jogos de ritmo como o osu!lazer, confira se o jogo está usando o driver cuja área você alterou, porque o suporte integrado do jogo pode aplicar outra configuração. A integração foi desenvolvida com uma Wacom CTL-472 e ainda aguarda teste físico. Outras mesas compatíveis com o OpenTabletDriver ainda não foram testadas.

## Por que meu mouse aparece duas vezes quando conecto o cabo?

Um único periférico pode apresentar várias interfaces ao Windows. O hub agrupa essas interfaces quando consegue identificar o aparelho. Também dá preferência ao cabo quando reconhece a mesma unidade pelo cabo e pelo receptor.

Se ainda aparecerem dois cartões, conecte o mouse uma vez de cada forma. Em **Preferências → Vincular conexões**, selecione as duas entradas. Uma delas pode estar offline. O vínculo fica salvo neste PC e pode ser desfeito depois. Se o cabo servir apenas para carregar, a leitura da bateria depende de o mouse continuar enviando dados pelo rádio.

## Projetos usados e créditos

| Projeto | Como participa do OnboardCore |
| --- | --- |
| [OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/v0.6.7) | Driver de mesa distribuído com a beta para aplicar a área da mesa. Licença LGPL-3.0. |
| [ViGEmBus](https://github.com/nefarius/ViGEmBus) | Driver que cria o controle virtual de Xbox 360. O instalador opcional da versão 1.22.0 acompanha o ZIP. O projeto foi arquivado. O driver usa a licença BSD-3-Clause. |
| [OpenRazer](https://github.com/openrazer/openrazer) e [Solaar](https://github.com/pwr-Solaar/Solaar) | Referências de documentação para entender protocolos de periféricos. As consultas aos dispositivos são feitas pelo próprio OnboardCore. |
| [.NET Runtime](https://github.com/dotnet/runtime) | A cópia em Extras/Tablet/dotnet permite executar o OpenTabletDriver sem instalar o runtime separadamente. |

As licenças e o código-fonte correspondente do OpenTabletDriver acompanham o pacote em **Extras/Licencas**. Os avisos do runtime .NET ficam junto dele. No repositório, os textos de licença de terceiros estão em [third-party](third-party/).

## Marcas e avisos legais

O OnboardCore é um projeto independente e de código aberto. Ele não é afiliado, patrocinado, endossado nem suportado oficialmente por nenhum fabricante de hardware ou software citado neste documento.

Microsoft, Windows, Xbox, Sony, DualShock, Wacom e demais nomes de empresas e produtos mencionados são marcas de seus respectivos titulares. Eles aparecem aqui apenas para descrever compatibilidade.

O suporte a protocolos de dispositivos foi desenvolvido por interoperabilidade e não usa firmware, SDKs ou softwares proprietários dos fabricantes. Alterar configurações gravadas na memória do periférico é feito por sua conta e risco. Anote seus ajustes antes de modificá-los.

## Desenvolvimento e testes

O projeto usa **Rust e Tauri 2**. O processo em segundo plano cuida dos dispositivos. A interface abre em um processo separado, o que permite fechar o painel e continuar acompanhando as baterias pela área de notificação.

Para compilar no Windows, use Rust estável com o target x64 MSVC, Visual Studio Build Tools com C++ e Windows SDK. Na raiz do projeto, execute:

```powershell
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Para gerar o ZIP portable, execute `python scripts/package_windows.py target/release OnboardCore-0.2.0-beta-Windows-x64.zip`. O script verifica o SHA-256 das dependências baixadas. Use `--cache DIRETORIO` para reaproveitar downloads. No target GNU x64, mantenha a WebView2Loader.dll da compilação junto aos executáveis. Para explorar a interface com dados de exemplo, abra `apps/desktop/frontend/index.html`.

A versão anterior foi testada com um controle por USB e um mouse sem fio pelo receptor de 2,4 GHz. A beta 0.2.0 passou pelos testes automatizados em Rust, pela compilação para Windows x64 e por testes de interface em Chromium. As novas integrações ainda precisam de testes em PCs reais. Consumo de memória, CPU, latência do controle virtual e polling rate efetivo ainda não foram medidos.

## Relatar problemas

Se algo falhar ou se você quiser pedir suporte a um periférico, informe o modelo completo, como ele estava conectado e o que aconteceu. Se o cartão mostrar **VID/PID**, inclua esses dois códigos para ajudar a identificar a revisão do aparelho.

[Abrir uma issue](../../issues) · [Arquitetura e critérios de teste](ARCHITECTURE.md)
