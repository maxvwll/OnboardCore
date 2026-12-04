# OnboardCore 0.2.0 beta · arquitetura de execução

O daemon enumera coleções HID e consulta o Configuration Manager por interface. O Container ID agrupa os registros locais de um dispositivo composto. O leitor de áudio Bluetooth complementa o inventário. As leituras proprietárias ativas e o parser DS4 usam cache por endpoint com intervalo de 30 segundos. Os eventos Win32 de hot-plug acordam o inventário. Falhas de telemetria preservam a possibilidade de descoberta genérica. A UI recebe snapshots por pipe.

O painel mantém inventário físico e filtros de bateria separados. Um vínculo explícito entre identidades fica no armazenamento local da UI. A tooltip nativa resume as fontes de porcentagem vistas pelo daemon antes dos vínculos manuais da UI. Uma gravação de perfil usa um processo auxiliar de curta duração. O daemon residente instala o hook dos botões laterais somente ao ativar uma atribuição. O hook ignora eventos sintéticos e trata apenas XBUTTON1/2. A UI controla o sensor/protocolo compatível e abre as APIs de Core Audio sob demanda.

Os drivers de terceiros ficam em Extras. O motor OTD iniciado pelo painel pertence a um Windows Job com KILL_ON_JOB_CLOSE. O driver OTD existente do usuário conserva seu ciclo de vida. O modo Xbox cria um target ViGEm e só informa atividade depois de encaminhar o primeiro report válido. Fechar a janela libera a sessão de emulação.

## Aceite da beta

| Pré-condição | Passos | Resultado esperado |
|---|---|---|
| Akko com várias coleções e Delux no USB | Abrir Todos, consultar o VID/PID, trocar para Com bateria | Um cartão por container conhecido em Todos. Em Com bateria aparecem só as fontes identificadas. |
| Duas unidades iguais | Conectar simultaneamente | Dois cartões quando o Windows fornece containers distintos. |
| Mouse recarregável em 2.4 GHz | Conectar cabo de dados com receiver presente. Se faltar identidade comum, vincular os caminhos nas preferências | Uma linha no painel depois do reconhecimento/vínculo. Sem telemetria válida não há porcentagem fabricada. |
| DS4 real | Comparar USB e BT, ativar modo Xbox, abrir joy.cpl e encerrar a janela | Porcentagem aproximada onde há report, tradução de comandos em Xbox e remoção do controle virtual ao encerrar. |
| Mouse genérico com laterais | Atribuir clique do meio a Voltar e soltar esse botão sobre um link. Fechar só a janela, testar de novo, depois encerrar pela tray | O navegador recebe o clique enquanto o daemon roda. Após encerrar, volta o comportamento original. |
| Mouse com perfil onboard válido | Alterar um estágio, reler, encerrar o hub e testar em outro computador | O estágio gravado continua no periférico. Releitura divergente mostra erro. |
| Headset ativo | Abrir Áudio, selecionar a saída, alterar volume e mute | A mesma saída no mixer do Windows acompanha a alteração. |
| Mesa CTL-472 e instalação limpa | Extrair ZIP, conectar mesa, alterar a área, testar no jogo e restaurar | O motor incluído lê o perfil absoluto e confirma os cinco valores. |
| Bateria abaixo do limite | Alterar limite em Preferências | Aviso no cartão se houver nível válido fora de carregamento. A tooltip mostra as porcentagens atuais. |
| Windows 11 em idle | Usar scripts/measure-idle.ps1 e conferir o processo do daemon no Process Explorer/PerfMon | Meta <15 MiB de working set e <0,5% de CPU média; registrar janela de medição e hardware. Pendente de bancada. |

## Referências de implementação e produto

- O G HUB e o Onboard Memory Manager distinguem edição de perfil residente e configurações em execução. A UI do hub separa Perfil do mouse dos ajustes globais. [Logitech G HUB](https://www.logitechg.com/ghub) · [Onboard Memory Manager](https://support.logi.com/hc/en-us/articles/360059641133-Onboard-Memory-Manager)
- Razer, Redragon e Delux distribuem suporte por modelo. O adapter Razer verifica modelo, resposta, transação, checksum e identidade para edição de DPI. O adapter Delux implementa as consultas de status anunciadas pelo hub oficial da família 3554. Para revisão sem documentação: **precisa de captura USB (Wireshark + USBPcap)**. [OpenRazer](https://github.com/openrazer/openrazer/tree/master/driver) · [Razer Synapse](https://www.razer.com/synapse-4) · [Redragon downloads](https://redragonshop.com/pages/software) · [Delux Hub](https://www.controlhub.top/delux/) · [Modelos e interfaces da família](https://www.controlhub.top/delux/cfg.json)
- BatteryTray e Wireless Device Battery Monitor foram referências para porcentagem na tray e fontes por protocolo. O post exato do X não foi identificado. [BatteryTray](https://github.com/qu1ncky/BatteryTray) · [Wireless Device Battery Monitor](https://github.com/raeAllen17/Wireless-Device-Battery-Monitor)
- No ecossistema osu!, o próprio Hawku aponta para OTD. A integração usa a CLI da versão empacotada. [Hawku TabletDriver](https://github.com/hawku/TabletDriver) · [OpenTabletDriver 0.6.7](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/v0.6.7)

A matriz de suporte atual por modelo está no [README](README.md). As seções abaixo preservam o desenho original, inclusive hipóteses e marcos anteriores.

---

## Documento de projeto original e critérios de bancada

O texto abaixo registra o primeiro corte de inventário HID e os critérios originais. As descrições do que estava implementado naquele corte são históricas.

# OnboardCore · arquitetura e validação

**Alvo:** Windows 10/11 x64, execução na sessão interativa do usuário. O primeiro corte percorre o caminho real de uma coleção HID, da enumeração até a janela. A prova de capacidade para protocolos proprietários vem depois, unidade por unidade.

| Disponível no código | Fronteira atual |
|---|---|
| Registry ordenado, fallback genérico, estado de bateria opcional, capacidades por ajuste e ProfileEngine por sessão | Plugins especializados, escrita física e encaminhamento LIVE a aplicativos ainda precisam de adapters |
| Tray Win32, inventário de metadados HID, hot-plug e reconciliação ao retomar o Windows | A chave operacional é o path da coleção. Um periférico composto pode gerar várias linhas. O estado do receptor vale para a interface USB |
| Pipe do daemon para a UI, histórico offline da sessão, janela principal e mini-painel | Enumeração GATT, fonte de controles sem HID e vínculo persistente entre transportes são extensões especificadas |
| Prévia com DPI, bateria e carregamento simulados | O daemon lê input reports de gamepad DS4 Sony v1/v2 por USB e BT estendido. Nos outros modelos só apresenta metadados HID |

## 1. Contratos em Rust

`onboardcore-core` usa apenas a biblioteca padrão. `Endpoint` contém dados de descoberta. `DeviceSnapshot` descreve a visão para leitura. `DeviceCapabilities` separa as capacidades de leitura do conjunto de pares **ajuste × modo**. Bateria ausente, nível desconhecido, 0%, carregando e carga completa têm representações distintas. `Percent` só admite valores entre 0 e 100.

- ONBOARD: configuração gravada na memória do periférico; continua valendo sem o OnboardCore rodando.
- LIVE: configuração aplicada pelo daemon enquanto ele roda (ex.: remapeamento por software, perfil por app em foco). Deixa de valer quando o daemon fecha.
- READ_ONLY: o dispositivo só reporta status; não há o que persistir.

`DriverRegistry::resolve` procura VID/PID, depois o par usage page/usage completo, a categoria inferida e finalmente `GenericHidDriver`. A mesma chave só aceita uma factory. Uma família que compartilha VID/PID faz o dispatch de suas revisões dentro desse plugin. A factory recebe o endpoint inteiro e pode declinar (`Ok(None)`). Uma falha de transporte volta ao chamador. Uma regra por classe sozinha nunca é autorização para escrever. Nome de produto e fabricante só rotulam a interface.

Cada `DeviceDriver` representa uma sessão, inclusive em aparelhos idênticos. O engine verifica presença, modo e feature. Em ONBOARD, delega um ajuste ao driver. O plugin precisa validar os valores aceitos por aquela revisão e confirmar a gravação antes de retornar sucesso. Em LIVE, a implementação atual resolve mapas de botão, com regra do app em foco tendo prioridade sobre a global. Fechar a sessão descarta as regras. A captura/entrega do evento pelo Windows ainda precisa de backend. Gravar preferências em disco, isoladamente, não aplica um perfil.

## 2. Camadas e ciclo de vida

```mermaid
flowchart TD
    hid["Transporte HID · metadados"] --> discover["Discovery · endpoints e identidade"]
    ble["Transporte GATT · previsto"] --> discover
    game["API de controles do SO · prevista"] --> discover
    discover --> registry["DriverRegistry"]
    registry --> generic["GenericHidDriver"]
    registry --> plugin["Driver especializado · previsto"]
    generic --> snap["Snapshot e capacidades"]
    plugin --> snap
    plugin --> engine["ProfileEngine e persistência"]
    engine --> daemon["Daemon Rust"]
    snap --> daemon
    daemon --> tray["Tray Win32 residente"]
    tray -->|abre| ui["UI Tauri 2"]
    daemon -->|pipe de snapshots| ui
```

**Transport.** O daemon Windows chama `hidapi` para enumerar paths, strings, VID/PID, usage e tipo de barramento. Ele não solicita relatórios de entrada das coleções padrão de teclado/mouse. O Windows reserva essas coleções ao sistema. Uma coleção vendor-defined separada pode permitir troca de reports se as permissões, o protocolo e a revisão forem compatíveis. Em controles, conferir a coleção e a possibilidade de acesso compartilhado. Para eventos de entrada suportados pelo SO, Raw Input é uma rota documentada. A atribuição de eventos a um dispositivo e a supressão do evento original são problemas distintos. [Coleções abertas pelo Windows](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/top-level-collections-opened-by-windows-for-system-use) · [Raw Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/using-raw-input)

**Discovery e hot-plug.** Primeiro a tray registra uma janela Win32 oculta para notificações de interfaces HID. Em seguida dispara o inventário inicial. Chegada e remoção rearmam um timer único de 200 ms para agregar eventos de coleções compostas. Um worker reenumera e compara a lista por path. Interface ausente fica offline, retorno do mesmo path a reativa, e a UI recebe um snapshot completo. O timer é cancelado ao disparar. A retomada do sistema também provoca reconciliação. Em falha de enumeração, o painel informa que preservou a última leitura. Nesta versão há até 128 entradas offline na memória. Encerrar o daemon limpa o histórico. [Notificações de dispositivos](https://learn.microsoft.com/en-us/windows/win32/devio/registering-for-device-notification)

**GATT e controles fora de HID, planejados.** No WinRT, usar `DeviceWatcher` com Added/Updated/Removed e reconciliação após EnumerationCompleted. Resolver o serviço do endpoint BLE pareado e acessível, descobrir características e consultar suas propriedades. Preferir notificação confirmada pelo dispositivo. Percentual e estado de carga têm evidências distintas. Ausência, acesso negado ou timeout resultam em valor desconhecido. Uma fonte de classe como `Windows.Gaming.Input.RawGameController` precisa integrar o inventário para controles que o Windows não expõe como HID utilizável. Correlacionar as fontes antes de publicar a linha física. [WinRT GATT client](https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/gatt-client) · [DeviceWatcher](https://learn.microsoft.com/en-us/uwp/api/windows.devices.enumeration.devicewatcher) · [RawGameController](https://learn.microsoft.com/en-us/uwp/api/windows.gaming.input.rawgamecontroller)

### O mesmo mouse no cabo, no dongle e no Bluetooth

Uma unidade física pode ter três endpoints com VID/PID, path e até serial diferentes. A gravação ONBOARD é física, mas a capacidade de alterá-la pode existir somente pelo cabo. Toda troca exige novo probe de capacidades.

| Evidência | Decisão |
|---|---|
| Mesmo path em uma enumeração | Atualizar a sessão do endpoint. Depois de remover/reconectar, invalidar handles e reavaliar capacidades |
| Mesmo ContainerId válido para múltiplas funções | Candidato a agrupamento local das funções daquele container. Distinguir o container do receptor dos periféricos atendidos por ele |
| Mesmo identificador **da unidade**, de origem validada, no mesmo namespace, em dois transportes | Reutilizar o ID lógico da unidade. `compare_units` cobre a comparação no core |
| Mesmo nome, VID/PID, categoria, endereço BT transitório ou serial genérico | Manter unidades separadas. Esses dados podem coincidir em dois exemplares |
| Ausência de evidência comum | Mostrar entradas separadas. Uma futura ação “Vincular transportes” permite confirmar e desfazer um vínculo local. Revalidar quando o usuário troca o aparelho ou o receptor |
| Cabo e rádio disponíveis simultaneamente | Futuro agregador mantém os dois endpoints e um canal ativo por operação. Prioridade indicada pelo plugin. Uma remoção só põe a unidade offline quando o último endpoint confirmado sair |

No código entregue, nenhum plugin atesta um ID físico e o agregador persistente ainda não está integrado. Assim, a sequência cabo → 2.4 GHz → BT pode produzir três entradas. A família comercial “G Pro” também não implica que o modelo testado ofereça esses três modos. A string **2.4GHz** requer evidência de link rádio com o periférico. Um dongle espetado é, por si, apenas uma interface USB presente. [Container ID no Windows](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/container-ids)

### Processos, IPC e persistência

- **Daemon** é um executável Rust iniciado pelo usuário. Espera mensagens do Windows e mantém estado. A dependência Tauri fica exclusivamente no binário da UI. Encerrar a UI libera a WebView. Encerrar o hub fecha a janela filha.
- **IPC atual** usa um pipe anônimo herdado pela UI filha, unidirecional e local. Cada linha contém um objeto JSON com versão, número de ativação, tipo de painel, erro e lista completa de dispositivos. Um writer dedicado coalesce atualizações e conserva o frame mais recente. Um cliente lento não bloqueia a tray. A UI consome o snapshot inicial e invalida o cache por evento. O nome do produto é tratado como texto.
- **Próxima etapa de escrita** exige canal de retorno. Comandos tipados devem incluir request ID, ID lógico, geração do endpoint, ajuste, valor e modo. Serializar escritas por unidade, rejeitar geração antiga, conferir capacidade novamente no daemon. Se o cabo sair entre envio e confirmação, marcar resultado desconhecido, reler ao reconectar e oferecer nova aplicação explícita. Evita repetir gravações de flash em um retry automático.
- **Perfis** vivem em camadas. Regras LIVE ativas ficam na memória do engine. Futuras configurações desejadas e vínculos manuais cabem em um JSON versionado por usuário em LocalAppData, com arquivo temporário, substituição atômica e migração. Um app focado seleciona uma regra LIVE. Um comando ONBOARD bem-sucedido deixa o valor no hardware. Hoje apenas preferências visuais do painel usam localStorage.

### Mini-painel e custo residente

| Estratégia | Primeira abertura | Depois de fechar | Custo operacional |
|---|---|---|---|
| WebView pré-aquecida e oculta | Rápida após o boot inicial | Processos e working set da UI podem continuar residentes | Multiplica o custo de manter um painel raramente aberto |
| Tray Win32 e UI sob demanda **(implementada)** | Inclui inicialização de processo e WebView2 | O daemon volta a ser o único processo do produto | Aceita latência no primeiro clique e exige IPC para reidratar o painel |

Medir separadamente a latência do clique até o primeiro inventário e a soma dos processos com a UI aberta. Recomendo manter a abertura sob demanda. É coerente com um hub que passa horas na tray e recebe poucos cliques. No Windows, Tauri usa WebView2. [WebViews do Tauri](https://v2.tauri.app/reference/webview-versions/)

### Dependências e extensão futura

| Crate | Versão | Uso |
|---|---:|---|
| `hidapi` | 2.6.3 | Enumeração Windows com backend `windows-native`. Futuras sessões por path de coleção permitida |
| `windows-sys` | 0.61.2 | Janela de mensagens, notificações de dispositivos e ícone nativo na tray |
| `windows` | 0.62.2 proposta | Adapter WinRT para BLE/GATT, DeviceWatcher e controles de jogo. Habilitar só as features usadas |
| `tauri` / `tauri-build` | 2.13.0 / 2.8.0 | UI e empacotamento de recursos estáticos |
| `serde_json` | 1.0.154 | Frames locais do inventário e leitura pela UI. Resoluções transitivas em Cargo.lock |

Os drivers previstos são plugins Rust registrados em compilação, sem dependência de DLL ABI de Rust. Separar cada protocolo em crate quando houver um primeiro fixture reproduzível e um teste de probe. Linux pode acrescentar um transporte próprio e reaproveitar os contratos. [hidapi](https://docs.rs/hidapi/2.6.3/hidapi/) · [windows](https://docs.rs/windows/0.62.2/windows/)

## 3. Matriz de protocolos

**Como ler a confiança.** “Documentado” indica especificação ou declaração do fabricante/SO. “Engenharia reversa da comunidade” indica implementação pública da família de protocolo. “Suposição” identifica uma hipótese específica do modelo ou revisão, ainda sem evidência. Nenhuma linha abaixo representa validação de bancada desta entrega.

| Benchmark | O que o Windows pode fornecer | Caminho adicional e limite | Modo no hub | Confiança e referência |
|---|---|---|---|---|
| Logitech G Pro, referência concreta **PRO Wireless** | Mouse HID e metadados do endpoint USB. O receptor pode aparecer mesmo com o mouse desligado | HID++ 2.0 em coleção compatível, com roteamento ao periférico pelo receptor. Descobrir features de resolução e onboard profiles, consultar estágios/slots aceitos, gravar, confirmar e testar após cortar energia. Mensagens HID++ podem usar output/input reports. Uma feature HID++ não equivale automaticamente a um HID Feature Report | READ_ONLY hoje. ONBOARD para estágios de DPI e perfil após validação. LIVE apenas se o hub oferecer regra de software própria. Não generalizar aos demais G Pro | **Documentado** para produto e LIGHTSPEED. **Engenharia reversa da comunidade** para associação do modelo/driver e gerenciamento de perfis. [Logitech](https://www.logitechg.com/pt-br/shop/p/pro-wireless-mouse) · [libratbag](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g-pro-wireless.device) · [Solaar](https://pwr-solaar.github.io/Solaar/capabilities/) |
| DualShock 4 **USB** | Controle HID, identificação e acesso a coleção de gamepad quando disponível | Interpretar status de bateria e carga do **input report USB**. Nível reportado em faixas. Presença do cabo não prova carga ativa. Separar cheio, carregando e valor inválido | READ_ONLY, parser implementado e testado com reports sintéticos | **Documentado em implementação pública** do driver Linux; tradução ao backend Windows e revisão da unidade exigem bancada. [hid-playstation](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c) |
| DualShock 4 **BT** | Pareamento Bluetooth, interface de controle e reports HID conforme o modo ativo | Parser próprio do formato BT. Verificar se a unidade entrega report estendido com status e integridade esperada. Report básico ou curto deixa status desconhecido. BT clássico não implica BLE BAS | READ_ONLY, parser implementado e testado com reports sintéticos | **Documentado em implementação pública** com variantes USB/BT. Clones ficam como **suposição** até identificação. [hid-playstation](https://codebrowser.dev/linux/linux/drivers/hid/hid-playstation.c.html) |
| Akko TAC75 | Classe de teclado/coleções conforme a revisão. Descritores e strings quando disponíveis | Configuração proprietária. Para descobrir se usa feature/output report ou outro canal e se os perfis sobrevivem sem utilitário, **precisa de captura USB (Wireshark + USBPcap)**. Registrar modelo exato, sem misturar TAC75 e TAC75 HE | READ_ONLY. ONBOARD indeterminado. LIVE oculto | Utilitário **documentado** pela Akko. Semântica de escrita/flash desta revisão é **suposição**. [Compatibilidade Akko](https://en.akkogear.com/faq/what-software-or-driver-should-i-use-to-remap-keys-and-program-the-rgb-on-my-akko-keyboard/) |
| Delux M600 | Mouse/coleções e barramento. O transporte final atrás de um dongle precisa de confirmação | Driver do fabricante listado. Para DPI, botões, bateria proprietária e persistência, **precisa de captura USB (Wireshark + USBPcap)**. Validar cada revisão e transporte | READ_ONLY. ONBOARD e LIVE ocultos até evidência por ajuste | Existência de software **documentada**. Protocolo e memória da unidade são **suposição**. [Delux](https://www.deluxworld.com/en-service.html?page=2) |
| Darmoshark, modelo em aberto | Categoria pela usage ou classe e presença da interface | Sem variante informada. Usar somente metadados e BAS se comprovado. Nenhuma generalização sobre rádio, bateria, DPI ou flash da marca | READ_ONLY | Inferência de categoria **documentada** pelo HID. Comportamento do exemplar é **suposição**. [Coleções HID](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/top-level-collections) |
| Wooting 60HE | Coleções de teclado e possíveis funções adicionais do firmware | Fallback reconhece teclado pela função. Recursos analógicos, atuação e configuração exigiriam integração específica. O SDK analógico é uma referência distinta do configurador Wootility | READ_ONLY no fallback | SDK **documentado** pelo fabricante. Coleções expostas pelo firmware do exemplar são **suposição** até enumeração. [Wooting Analog SDK](https://github.com/WootingKb/wooting-analog-sdk) |
| GameSir T7 | Controle com fio no Windows. A exposição como HID acessível depende da pilha de gamepad | Se só aparecer em API de controles do SO, coletar classe/presença via WinRT. O adapter atual só enumera HID. O modelo T7 com fio especifica ausência de bateria | READ_ONLY, sem medidor de bateria. Suporte à descoberta fora de HID pendente | Cabo, ausência de bateria e suporte Windows **documentados**. Fonte de enumeração do exemplar é **suposição**. [GameSir](https://gamesir.com/pt-BR/products/gamesir-t7/buy?variant=46463826723050) |
| Genérico HID / BLE | Descritores de coleção, classe, VID/PID e strings quando existirem. Em BLE, serviço e propriedades via GATT se houver acesso | Battery Service: ler Battery Level se legível ou notificado. Carga exige campo padrão de status válido, quando oferecido. Ausência de BAS ou falha de acesso deixa bateria desconhecida. Um input report arbitrário nunca é tratado como porcentagem | READ_ONLY. Sem controle de DPI/remapeamento | **Documentado** para HID e BAS. A presença de uma característica é verificada em runtime. [Bluetooth SIG BAS 1.1](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html) · [GATT no Windows](https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/gatt-client) |

USBPcap observa o trecho USB de uma conexão, inclusive host ↔ receptor. A captura desse trecho não comprova o protocolo no ar. Para Bluetooth, usar evidência apropriada ao transporte. Para cada plugin, versionar fixtures mínimos de telemetria com transporte, origem, revisão de firmware e resultado observável. O parser DS4 usa o layout publicado em hid-playstation.c. Nenhum comando de gravação proprietário integra esta entrega.

## 4. Interface e marca

O layout usa #0A0A0B no fundo, #141416 nos painéis, #F5F5F7 no texto, #FFFFFF no foco e #27272A / #E4E4E7 nas bordas e destaques. Texto e forma identificam carga, offline e modo. O grupo “Outros” preserva endpoints com categoria inconclusiva. Um grupo vazio desaparece, inclusive após filtrar offline.

**Wireframe textual da janela principal** — a tabela segue a ordem de leitura da tela.

| Região | Conteúdo e ação |
|---|---|
| Cabeçalho | OC · OnboardCore à esquerda. Origem dos dados e ação “Mini-painel” à direita |
| Título | Periféricos · contagem das interfaces presentes |
| Inventário | Seção Mouse, Teclado, Controle ou Outros conforme as linhas visíveis. Cada linha traz nome, metadados, transporte e presença |
| Extremidade de cada linha | Badge ONBOARD, LIVE ou READ_ONLY conforme capacidades. Dois badges se a unidade oferecer ajustes nos dois modos. Nível conhecido em porcentagem, texto “Carregando” ou “Carga completa” somente com evidência. Abaixo ou no limiar, aviso “Bateria baixa” quando não estiver carregando ou cheio |
| Ajustes | Exibir controle somente para a combinação suportada e online. Na prévia, “Editar DPI” abre os estágios do mouse simulado e valida a entrada. O inventário real não oferece gravação |
| Preferências | “Mostrar offline”, limiar de alerta de 1% a 50%, padrão 20%. Preferências mantidas entre aberturas. O alerta implementado é visual no painel, sem toast do Windows |
| Estados vazios e erros | Nenhuma interface gera estado vazio. Falha do daemon sinaliza fonte indisponível. Uma bateria sem leitura não vira 0% |

**Wireframe textual do mini-painel.** Cabeçalho com OC, nome e “Abrir inventário”. Abaixo, contagem de interfaces presentes e grupos compactos com nome, transporte, presença, modo, nível e aviso quando cabíveis. Omite metadados extensos e preferências. A janela abre próxima ao cursor, limitada à área útil do monitor. Pode rolar se houver muitos periféricos. O X fecha a janela. O menu nativo da tray também permite encerrar o daemon.

**Logo.** O contorno fechado externo forma o O, e o arco interrompido à direita forma o C. A versão de 16 unidades usa traço interno mais espesso proporcionalmente. O preenchimento escuro e a borda clara separam a marca de fundos claros e escuros. Os SVGs contêm somente formas e viewBox explícito. [OC 16 × 16](assets/oc-16.svg) · [OC 256 × 256](assets/oc-256.svg)

## 5. Testes e critérios de aceite

**Estado da verificação.** Nove testes de integração do core e dois testes do parser DS4 executados em Linux com Rust 1.95.0. UI exercitada em Chromium headless com arquivos locais e com uma ponte IPC simulada. O workspace passou em cargo check para x86_64-pc-windows-gnu e os dois binários Windows foram compilados em release por cross-compilation. Execução no desktop Windows, acesso a periféricos, consumo e latência de abertura permanecem sem medição. O resultado com mocks não certifica um firmware.

| Caso | Pré-condição | Passos | Resultado esperado / evidência |
|---|---|---|---|
| Identificação dinâmica e precedência | Mock com VID/PID, usage e classe conflitantes | Registrar na ordem inversa, trocar/remover nome, remover evidências uma por vez | Mesmo driver com nome diferente. Ordem ID → usage → classe → genérico. Executado no core |
| Probe incompatível e chave duplicada | Dois probes de especificidade diferente | Fazer o mais específico declinar. Depois simular desconexão e tentar registrar a mesma chave | Declínio avança. Falha de I/O permanece observável. Registro duplicado não substitui o anterior. Executado |
| Fallback sem bateria | Mouse, teclado e controle com IDs desconhecidos | Inferir categoria. Tentar aplicar mapa de botão em todos os modos. Repetir com transporte diferente | READ_ONLY, nenhum ajuste gravável. Sem capability de carga ou porcentagem implícita. Executado com mocks |
| BAS parcial | Mock BLE com Battery Level confirmado, sem status de carga | Fornecer 0%, remover amostra, ativar status explícito e repetir como USB | 0% válido e desconhecido se distinguem. Carga só aparece após confirmação e no endpoint correto. Executado com mocks; WinRT físico pendente |
| Hot-plug e retomada | Windows com dispositivo HID composto, tray aberta | Conectar, retirar durante enumeração, reconectar, suspender/retomar. Alternar “Mostrar offline” | Snapshot converge para interfaces atuais. Mesmo path não duplica. Offline só aparece habilitado. Nenhuma abertura de coleção exclusiva para input. Implementado, bancada pendente |
| Duas unidades e três transportes | Mouses idênticos; unidade trimodo ou fixture com ID validado pelo plugin | Testar cabo → receptor → BT, dois links simultâneos, dois exemplares com mesmo VID/PID e ausência de serial | Com chave forte comum, uma unidade lógica e capacidades por enlace. Sem prova, manter separadas. Comparação de IDs testada; agregação física pendente |
| Receptor ligado, mouse desligado | Receptor com protocolo conhecido | Desligar só o mouse, reconectar e remover só um dos links | Genérico informa presença USB do receptor. Plugin só informa presença por rádio com status do periférico. Bancada pendente |
| DualShock 4 | DS4 original em USB e BT; identificar revisão | Capturar amostras desconectado da energia, carregando e cheio. Repetir com report curto ou sem campo de status | Selecionar parser por transporte. Exibir nível aproximado/fonte, não inferir carga por cabo. Campo ausente/inválido vira desconhecido. Parser implementado; bancada pendente |
| Escrita ONBOARD | Mock gravável ou plugin validado com perfil de teste recuperável | Aplicar estágios, reler, encerrar daemon, desligar/religar mouse. No hardware, verificar também em outro host sem suíte de fabricante | Valor permanece no periférico. Mock preserva memória após drop. Na perda de confirmação, não declarar sucesso. Teste físico pendente |
| LIVE por app | Mock com remapeamento LIVE e duas aplicações | Definir mapa global e override por foco, alternar app, limpar sessão, reiniciar | Apenas o foco correto recebe override. Reset do engine remove LIVE; memória do mock preservada. Executado no core. Interceptação física pendente |
| Limiar de bateria | Prévia com 18%, carga inativa e limite 20% | Mudar para 15% e voltar para 18%. Abrir mini-painel. Conferir dispositivo carregando ou offline | Aviso discreto inclusive na igualdade, sem aviso ao carregar ou offline. Preferência persiste ao reabrir. Fluxo de limiar exercitado no navegador |
| Coleções exclusivas e variantes | Windows 10 e 11 com Akko, Delux, Wooting e Darmoshark | Usar teclado/mouse normalmente durante o inventário; conferir interfaces com Device Manager e descritores. Tentar abrir controles não suportados | Entrada nativa permanece funcional. Ajustes ausentes. Inventário de cada revisão registrado. Bancada pendente |
| GameSir T7 fora de HID | T7 conectado e visível para a API do SO | Comparar enumeração HID e RawGameController com o mesmo controle | A versão com o adapter de classe deve listar um controle sem bateria. Se só a segunda API enxergar, registrar lacuna na versão atual |
| UI e ciclo do processo | Daemon release e WebView2 instalado | Abrir/fechar mini e janela dez vezes, trocar monitor/escala, abrir painel durante desconexão, encerrar pela tray | Um painel por daemon, grupos sem linhas ocultos, snapshot atualizado, ícone utilizável, processo UI termina ao fechar. Layout/estado vazio testados no navegador; ciclo Win32 pendente |
| Taxa de consulta de bateria | Adapter com contador por unidade/instante e opção de desabilitar notify no fixture | Observar dez minutos, alternar visão, simular timeout e reconexão rápida | Para leituras ativas da mesma unidade, diferença ≥ 30 s inclusive após falha. Notificação pode chegar antes sem nova consulta. O daemon tenta ler um report por endpoint DS4 online a cada 30 s. Medir o adapter integrado |
| RSS e CPU | Windows 11 x64 release, UI fechada, 0/1/3 periféricos em ensaios separados | Seguir o procedimento abaixo. Repetir após abrir/fechar a UI | Máximo amostrado do working set < 15.000.000 bytes; CPU média < 0,5% de um processador lógico. Sem medição nesta entrega |

### Medição no Windows 11

Mantive as metas como **critérios de bancada**. O limite de 15 MB é apertado para working set total com componentes WinRT e DLLs compartilhadas. Ele deve ser testado novamente ao acrescentar GATT. Ainda não há base para trocar o limite por outro número. Interpretei “no máximo a cada 30 s” como **no máximo uma consulta ativa por unidade a cada 30 segundos**, inclusive após uma tentativa malsucedida. A implementação futura usa relógio monotônico, notificações preferenciais, backoff em falhas e consolidação de status; nunca faz polling a cada repaint. Para DS4, processar reports de entrada recebidos e publicar somente mudanças de nível/faixa ou carga. A taxa de reports nativos pode ser maior.

1. Usar o build release fora do debugger. Registrar versão do Windows, processador, memória, firmware, transporte e número de endpoints. Fechar o painel. Repetir com 0, 1 e 3 periféricos, incluindo um BLE quando esse adapter estiver pronto.
2. Rodar `.\scripts\measure-idle.ps1`. O script espera 120 s, amostra uma vez por segundo durante 600 s e guarda o maior working set amostrado do PID do daemon. Usa MB decimal. Para cada cenário, realizar três rodadas e guardar os resultados individuais. O máximo amostrado não equivale ao pico absoluto entre amostras.
3. CPU é `100 × Δ(user + kernel do processo) / Δtempo real`, sem dividir pelos processadores lógicos. Corresponde a um critério mais exigente que a porcentagem normalizada da máquina inteira no Gerenciador de Tarefas. Usar PerfMon/Process Explorer para conferir **Working Set** e **% Processor Time** da instância/PID. ETW com WPR/WPA ajuda a localizar wakeups e stacks se falhar.
4. Repetir depois de dez ciclos de abertura e fechamento do painel. Medir à parte o conjunto daemon + UI + processos WebView2 com a janela aberta. Cronometrar clique até primeiro snapshot útil em abertura fria e quente. Abrir o mini-painel encerra a condição de idle daquele ensaio.
5. Validar o intervalo de bateria por timestamps no ponto de leitura efetiva do transporte. Contar notificações, tentativas e sucessos separadamente. Se algum cenário exceder o orçamento, anexar o trace e o número de endpoints antes de rever a meta. [WorkingSetSize](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters) · [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)

## 6. Rust + Tauri ou C# neste projeto?

| Questão prática | Onde C# ajudaria | O que a escolha atual exige |
|---|---|---|
| Chegar à primeira bateria visível no Windows | WinRT, eventos, async/await e depuração no Visual Studio reduzem o caminho entre um exemplo da Microsoft e um protótipo | Trabalhar com projeções, features de crates, ownership dos callbacks e erros de transporte |
| Manter uma aplicação de tray | Windows Forms já fornece NotifyIcon e menu. WPF oferece binding de dados para a janela | Manter ciclo de mensagens Win32, DPI da janela, reinício do Explorer, IPC e WebView2 |
| Investigar falhas e evoluir rápido | Debugger gerenciado, tooling de UI e integração com APIs Windows facilitam a investigação por um dev júnior | Aprender a depurar três fronteiras: Rust/Win32, o pipe entre processos e JavaScript/WebView |
| Publicar e manter baixo consumo | .NET permite deployment dependente do runtime ou self-contained. Native AOT pode servir a um daemon compatível; trimming, reflexão e carregamento dinâmico exigem cuidado | Rust elimina o GC do daemon e permite escolher suas dependências. A UI ainda paga o custo do WebView2; o orçamento depende de medição dos dois processos |
| Reaproveitar trabalho no Linux | A lógica C# pode ser portátil. UI WPF/WinForms e backends Windows precisariam de substituição | O core e os testes já são portáveis. Discovery, tray e integrações físicas continuarão a exigir backends locais |

Para uma entrega rápida **exclusiva de Windows**, C# provavelmente economizaria mais tempo na tray, no GATT e na depuração do que na lógica de perfis. Protocolos sem documentação e identidade entre transportes continuariam exigindo as mesmas provas. Ao escolher Rust + Tauri, você abre mão dessa velocidade inicial em troca de praticar o controle explícito de recursos e manter o núcleo independente da plataforma. Só um ensaio equivalente nas duas stacks justificaria uma afirmação numérica de vantagem de RAM. [NotifyIcon](https://learn.microsoft.com/en-us/dotnet/desktop/winforms/controls/notifyicon-component-overview-windows-forms) · [Native AOT e limitações](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/)
