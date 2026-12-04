# OnboardCore

Um hub de periféricos para Windows 10 e 11, desenvolvido em Rust e Tauri.

O OnboardCore reúne informações e configurações de dispositivos em uma única interface. Em vez de abrir um programa diferente para cada periférico, você pode acompanhar baterias, consultar dispositivos conectados e acessar os ajustes disponíveis em um só lugar.

O projeto está em **beta**. Algumas funções ainda dependem do modelo do dispositivo, do protocolo utilizado e da versão do Windows.

## Download

A versão atual é a **0.2.0 Beta**, disponível em [Releases](https://github.com/maxvwll/OnboardCore/releases).

Baixe o arquivo para Windows x64, extraia o ZIP completo e execute `onboardcore-daemon.exe`. O aplicativo ficará disponível pela área de notificação do Windows.

## Recursos

- Identificação de periféricos USB e Bluetooth.
- Monitoramento de bateria em dispositivos compatíveis.
- Ajustes de ponteiro e botões do mouse.
- Configurações avançadas em modelos com protocolos suportados.
- Controle de volume das saídas de áudio.
- Modo experimental de controle virtual Xbox 360 para DualShock 4.
- Integração com OpenTabletDriver para ajustar a área de mesas digitalizadoras.

Nem todos os dispositivos oferecem os mesmos recursos. O suporte avançado ainda está sendo desenvolvido e testado.

## Desenvolvimento

O OnboardCore utiliza **Rust, Tauri 2, JavaScript, HTML e CSS**.

O projeto é dividido entre o processo responsável pelo monitoramento dos dispositivos e a interface desktop.

Para informações sobre compilação, estrutura e testes, consulte [ARCHITECTURE.md](ARCHITECTURE.md).

## Dependências e créditos

O OnboardCore utiliza componentes de terceiros, incluindo [OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) e [ViGEmBus](https://github.com/nefarius/ViGEmBus).

Cada projeto mantém sua própria licença. Os avisos e textos correspondentes estão disponíveis no diretório [third-party](third-party/).

O OnboardCore é independente e não possui afiliação oficial com os fabricantes mencionados.

## Feedback

Encontrou um problema ou quer solicitar suporte a um periférico?

[Abra uma issue](https://github.com/maxvwll/OnboardCore/issues) e informe o modelo, o tipo de conexão e o comportamento observado.

## Licença

O código original do OnboardCore é disponibilizado sob a [licença MIT](LICENSE). Os componentes de terceiros permanecem sujeitos às respectivas licenças.
