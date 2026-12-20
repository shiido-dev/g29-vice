# G29 Vice

Mod de direção para **Logitech G29** no GTA VI, desenvolvido por [shiido-dev](https://github.com/shiido-dev). O painel F3 mostra os pedais, a posição do câmbio em H, a direção antes e depois da correção e o RPM simulado.

## Compatibilidade

Testado durante o desenvolvimento com Windows x64, VODKA, GTA VI 1.0.2.1 (build 1794606036), ViceHook 0.3.5, SDL 3.4.22 x64 e G29 identificado como 046D:C24F. O câmbio Logitech é opcional no modo automático. Outras combinações ainda precisam de teste.

## Instalação pelo pacote Windows

1. Feche o jogo e o launcher. Confirme que já existe `vodka-win64/mods/ViceHook.dll` na sua instalação. Faça uma cópia do mod anterior se estiver atualizando.
2. Extraia `G29-Vice-windows-x64.zip` na pasta que contém `vodka-win64`, mantendo as subpastas. Se houver um `G29Menu.asi.disabled` antigo, guarde-o fora da pasta de mods antes de instalar.
3. Copie a SDL3.dll original da [SDL 3.4.22 x64](https://github.com/libsdl-org/SDL/releases/tag/release-3.4.22) para `G29-Vice/runtime/G29SdlRuntime_3_4_22.dll`. Preserve o adaptador `G29-Vice/runtime/SDL3.dll` que veio no pacote. Os dois arquivos são necessários.
4. Se usar Kerosene com F3 ocupado, altere a linha `clean_key=auto` para `clean_key=End` em `vodka-win64/mods/Kerosene/settings.ini`, com o jogo fechado.
5. Conecte o G29, abra `G29-Vice/Jogar-G29-F3.cmd` e inicie pelo launcher. Deixe a vibração do jogo em zero. Acione e solte os pedais uma vez para inicializar os eixos.

## Controles

| Tecla | Ação |
| --- | --- |
| F3 | Abrir ou fechar o painel |
| M com painel aberto | Alternar automático e manual no banco do motorista, com o acelerador solto |
| PgDn / PgUp | Diminuir ou aumentar a compensação em 1 ponto percentual |
| Num − / Num + | Ajustar a zona central em 0,1 ponto percentual |

A configuração inicial usa 22% de compensação e 1,5% de zona central. Os ajustes ficam em `vodka-win64/mods/G29Menu.ini`. No modo manual, pressione pelo menos 70% da embreagem para engatar. Se o motor apagar, solte o acelerador e mantenha a embreagem a fundo por 0,4 segundo.

## Limitações

O mod simula as seis relações e a ré pelos comandos de aceleração e frenagem do G29. A transmissão interna continua automática. O limitador atua a 6.800 RPM simulados. Em redução excessiva, há freio-motor e sobregiro. O adaptador bloqueia a vibração de controle no G29. Não há Force Feedback próprio.

Se o F3 não abrir, verifique se iniciou pelo atalho correto e procure `[G29] F3 ready` em `vodka-win64/mods/ViceHook.log`. Para desativar, feche o jogo, retire apenas G29Menu.asi da pasta mods e inicie pelo launcher comum. Restaure o atalho do Kerosene se o alterou.

## Desenvolvimento

Use Windows x64, PowerShell, Python 3.12 x64 e Rust estável com o alvo x86_64-pc-windows-msvc e rust-lld. Execute na raiz do repositório.

```powershell
.\build.ps1 -Test
.\build.ps1 -Test -Sdl 'C:\SDL3\x64\SDL3.dll'
.\release.ps1
```

O primeiro comando compila e testa a transmissão e as teclas. O segundo inclui os testes de entrada com dispositivos virtuais e uma DLL SDL local de confiança. O terceiro gera o ZIP e o SHA-256 em dist. Use a segunda verificação antes de publicar uma versão.

| Pasta | Função |
| --- | --- |
| src/input | Adaptador de entrada SDL, curva e telemetria |
| src/menu | Plugin ViceHook, painel e transmissão |
| tests | Testes locais sem abrir o jogo |
| package | Inicializador para distribuição |

Veja [créditos e dependências](NOTICE.md).
