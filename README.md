<p align="center"><img src="docs/banner.png" alt="Open Optimizer" width="100%"></p>

# Open Optimizer

Otimizador de Windows gratuito e de código aberto, **com todas as opções liberadas**: sem conta, sem login e sem licença.
Feito em Rust com [egui](https://github.com/emilk/egui).

[![Licença: MIT OR Apache-2.0](https://img.shields.io/badge/licen%C3%A7a-MIT%20%2F%20Apache--2.0-blue)](#licença)
[![Download](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FOpenWorld-lab%2FOpen-Optimizer%2Fmain%2FCargo.toml&query=%24.package.version&label=download&prefix=v&color=1d4ed8)](https://github.com/OpenWorld-lab/Open-Optimizer/releases/latest)

![Dashboard](docs/screenshots/dashboard.png)

## O que ele faz

- **Dashboard:** nota de desempenho de 0 a 100, uso ao vivo de CPU, memória, disco e ping, perfil da pontuação e "como chegar a 100".
- **Otimização Rápida:** aplica de uma vez tudo que é seguro, limpa os temporários e libera memória.
- **FPS Boost:** 159 ajustes em seções (privacidade, jogos, CPU, GPU, rede, armazenamento, serviços, mouse e teclado…), com busca e filtros.
- **Input Lag:** a cadeia periférico → sistema → vídeo → rede, com os ajustes de cada etapa.
- **Game Boost:** encontra jogos da Steam e da Epic e aplica GPU dedicada, prioridade alta e sem otimizações de tela cheia por jogo.
- **Apps:** programas instalados, cache de cada app e o que inicia com o Windows.
- **Memória e Processos:** liberar memória sem fechar nada, maiores consumidores e encerrar processos.
- **Rede:** a velocidade da internet ao vivo (download e upload a cada meio segundo), teste de velocidade com ping, download e upload máximos no servidor que você escolher (Ookla, Cloudflare, Vultr, LibreSpeed, Hetzner ou OVH), o tempo de resposta ao vivo do DNS em uso (do provedor, do roteador ou público), benchmark de 21 servidores DNS, troca reversível para o mais rápido e limpeza do cache de rede.
- **BIOS / Hardware:** XMP/EXPO, dual channel, link PCIe, ReBAR, HPET, Secure Boot, TPM e BIOS, com onde ajustar cada um.
- **Limpeza:** 24 categorias medidas antes de apagar, componentes do Windows, pastas vazias, espaço em disco e dispositivos fantasma.
- **Debloat:** anúncios, telemetria e serviços parados, e remoção de apps que vêm de fábrica.
- **Atualizações:** driver da placa de vídeo, programas desatualizados (winget) e drivers do Windows Update.
- **Personalização:** visual do Windows com prévia ao vivo, e preferências.
- **Leve e rápido:** abre na hora (a leitura do sistema roda em segundo plano, sem travar a janela) e se adapta ao tamanho da janela, de tela cheia a uma janela pequena de notebook.

**Tudo é reversível:** antes de cada mudança o valor anterior é salvo no Histórico (`%APPDATA%\OpenOptimizer\history.json`) e pode ser desfeito, um por um ou tudo de uma vez. Um ponto de restauração do Windows é criado antes da primeira otimização.

**O que cada ajuste faz de verdade:** todo ajuste é uma mudança concreta no Windows (valor de registro, serviço, tarefa agendada ou comando como `powercfg`, `netsh` e `bcdedit`), e o app lê o estado real do sistema para mostrar o que está aplicado. Os ajustes que dependem do seu hardware ou da edição do Windows conferem antes de mudar:

- se o PC já está do jeito pedido, o app diz **"já estava assim"** e não registra nada para desfazer;
- se a placa de rede não tem a opção (comum em Wi-Fi), se a placa de vídeo não é AMD, se o processador é híbrido (Intel 12ª geração ou mais nova, Ryzen X3D de dois CCDs) ou se a opção só vale no Windows Enterprise/Education, o app **avisa que não se aplica** em vez de fingir que aplicou;
- ao desfazer, volta **exatamente o valor que estava antes** (plano de energia, placa de rede, configuração de boot, MSI e afinidade da GPU), e não um "padrão" que poderia deixar o PC pior.

Seja realista quanto ao efeito: remover tarefas, telemetria e apps de fábrica e liberar espaço em disco dá ganhos reais, mas modestos. Vários ajustes de "FPS" e "input lag" mudam pouco num PC moderno; eles servem para tirar gargalos específicos, não para dobrar o desempenho.

## Prints

### Abertura

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/logo.png"><img src="assets/logo-claro.png" alt="Logo do Open Optimizer" width="160"></picture></p>

Ao abrir, a logo aparece solta no meio da tela: o quadrado azul surge, vai para o canto, revela o octógono com a seta enquanto o app carrega. Quando o app fica pronto, a logo se dissolve e a janela aparece.

### Telas

| FPS Boost | Input Lag |
|---|---|
| ![FPS Boost](docs/screenshots/tweaks.png) | ![Input Lag](docs/screenshots/inputlag.png) |

| Debloat | Personalização |
|---|---|
| ![Debloat](docs/screenshots/debloat.png) | ![Personalização](docs/screenshots/personalize.png) |

| Limpeza | Rede |
|---|---|
| ![Limpeza](docs/screenshots/cleanup.png) | ![Rede](docs/screenshots/network.png) |

| Configurações | Menu lateral aberto |
|---|---|
| ![Configurações](docs/screenshots/settings.png) | ![Menu aberto](docs/screenshots/menu-aberto.png) |

| Licenças de código aberto | Janela pequena |
|---|---|
| ![Licenças](docs/screenshots/licencas.png) | ![Janela pequena](docs/screenshots/janela-pequena.png) |

O menu lateral fica recolhido só com os ícones e se abre por cima da página quando o mouse passa por ele. Os anéis e barras de medição têm pontas arredondadas, o degradê azul e uma sombra suave no lugar do fundo preto. Na aba Rede, os medidores só trabalham enquanto a aba está aberta, e o teste de velocidade roda apenas quando você clica em **Testar velocidade**.

O teste de velocidade mede onde você escolher em **Onde medir**:

| Servidor | Onde fica | O que mede |
| --- | --- | --- |
| Automático (padrão) | Cloudflare, com um reserva da Vultr em São Paulo quando a Cloudflare pede uma pausa | download e upload |
| Ookla (Speedtest) | o servidor da rede Speedtest que responde mais rápido entre os 5 mais perto de você | download e upload |
| Cloudflare | a central mais perto de você | download e upload |
| Vultr | São Paulo, Santiago (Chile) ou Miami (EUA) | download (o upload vai para a Cloudflare) |
| LibreSpeed | Nova York (EUA) ou Frankfurt (Alemanha) | download e upload |
| Hetzner | Ashburn (EUA) | download (o upload vai para a Cloudflare) |
| OVH | Roubaix (França) | download (o upload vai para a Cloudflare) |

A escolha fica salva. Servidores longe dão números menores, porque a distância pesa na conexão: é útil para ver como a sua internet chega em outros países. Os gráficos do DNS em uso ficam ao lado de cada servidor, ou embaixo dele em janelas estreitas. Em janelas estreitas, os cartões se reorganizam (4 lado a lado viram 2 × 2, e colunas viram uma só) para nada ficar espremido.

## Como usar

Requisitos: Windows 10 ou 11 (64 bits).

1. Baixe o **[OpenOptimizer.exe](https://github.com/OpenWorld-lab/Open-Optimizer/releases/latest/download/OpenOptimizer.exe)** (página da versão: [Releases](https://github.com/OpenWorld-lab/Open-Optimizer/releases/latest)).
2. Dê dois cliques no arquivo. Não precisa instalar nada.

Se o Windows SmartScreen avisar que o app é desconhecido, clique em **Mais informações → Executar assim mesmo** (o executável não é assinado digitalmente).

**Inicia com o Windows:** na primeira vez que você abre, o Open Optimizer se registra para iniciar junto com o Windows, direto na bandeja do sistema (ícones perto do relógio) e sem a animação de abertura. Para desligar: **Configurações › Geral › Iniciar com o Windows**. Com o modo administrador ele usa uma tarefa agendada, então o Windows não pede permissão toda vez que o PC liga.

**Atualiza sozinho:** cada mudança enviada para este repositório é compilada automaticamente pelo GitHub Actions e vira o novo `OpenOptimizer.exe` da página de download. O app procura a versão nova quando abre e a cada 3 horas. Quando acha, baixa em segundo plano, confere o arquivo (SHA-256) e mostra **Reiniciar e atualizar**, com o nome da mudança. Se você não clicar, ele instala sozinho na próxima vez que abrir. A troca é só do arquivo do programa, no mesmo lugar: nada de desinstalar, e o início com o Windows continua funcionando. O número da versão (hoje **3.5.8**) fica no `Cargo.toml`: suba ele quando a mudança merecer um número novo, e o app mostra "Versão 3.5.9 disponível". Nada é publicado sem passar pelos testes (veja abaixo). Em **Configurações › Sobre › Atualizações** você vê a versão em uso, procura na hora e liga ou desliga **Instalar sozinho** (desligado, o app só avisa).

**Bandeja do sistema:** enquanto está aberto, o Open Optimizer fica com um ícone na bandeja. Clique nele para abrir a janela; com o botão direito, **Sair** fecha de vez. O X da janela só esconde ela na bandeja. No Windows 11 o ícone novo aparece primeiro dentro da setinha **^**; arraste para a barra se quiser ele sempre visível.

**Já estava assim:** se você aplica uma opção que o Windows já usava, o app avisa "já estava assim neste PC" em vez de ficar quieto, e a opção aparece no histórico como **Já estava assim** (sem nada para desfazer).

O app abre sempre como administrador, e o Windows pede permissão (UAC). Se você recusar, ele abre em **modo limitado**: os ajustes do usuário funcionam, mas os do sistema (HKLM, serviços, drivers) não.

### Opções de linha de comando

- `--autostart`: abre direto na bandeja e sem a animação de abertura (é como o Windows abre o app ao ligar o PC).
- `--screenshot arquivo.png`: abre, desenha a tela, salva uma imagem e fecha.
- `--self-test`: lista o estado de cada ajuste sem mudar nada.
- `--test-reads`: roda todas as leituras das telas (hardware, rede, apps, drivers…) sem mudar nada.
- `--dump-scripts`: imprime todos os scripts de PowerShell dos ajustes. Para conferir comandos e parâmetros sem executar nada:
  ```powershell
  .\OpenOptimizer.exe --dump-scripts > scripts.txt
  .\tools\check_scripts.ps1 scripts.txt
  ```
- `--test-roundtrip <ids…>`: aplica e desfaz os ajustes dados e confere se o registro voltou exatamente ao que era.

## Testes antes de publicar

Todo commit passa por uma checagem automática antes de virar download: compila com as dependências travadas, roda os testes, abre o app em `--self-test` e confere a sintaxe, os comandos e os parâmetros de todos os scripts de PowerShell que ele pode rodar. Se qualquer etapa falhar, nada é publicado e quem já tem o app continua na versão anterior. Para rodar no seu PC (depois de `cargo build --release`): `.\tools\quality_gate.ps1`.

## Licença

O Open Optimizer é código aberto, sob a licença **MIT** ou a **Apache 2.0**, à sua escolha ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). Você pode usar, estudar, modificar e distribuir, inclusive em projetos comerciais, desde que mantenha o aviso de copyright.

O programa usa 125 bibliotecas de código aberto de outros autores (egui, sysinfo, serde, image e outras), todas sob licenças permissivas (MIT, Apache 2.0, BSD, Zlib, ISC, Unicode). A lista completa, com a licença e os textos de cada uma, está em [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) e dentro do app em **Configurações › Licenças**. Para gerar a lista de novo depois de mudar as dependências: `python tools/third_party_licenses.py`.

Salvo indicação em contrário, qualquer contribuição enviada para inclusão no projeto é licenciada como acima (MIT OR Apache-2.0), sem termos adicionais.

## Aviso

Use por sua conta e risco. Os ajustes marcados como **risco médio** ou **alto** têm um trade-off, que o app explica antes de você aplicar. Crie um ponto de restauração antes de mudanças grandes.

Projeto independente, sem ligação com outros otimizadores comerciais.
