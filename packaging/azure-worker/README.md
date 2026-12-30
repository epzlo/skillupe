# Worker do catálogo no Azure

Configuração usada pelo worker contínuo do Skillupe em uma máquina virtual
Ubuntu `B2ats v2` (1 GiB RAM + 2 GiB swap) já existente na assinatura Azure
para estudantes. A máquina também mantém serviços pessoais do mantenedor, então
o worker roda isolado:

- usuário de sistema `skillupe`, sem shell de entrada;
- repositório clonado em `/opt/skillupe/repo`;
- segredos somente em `/etc/skillupe/crawler.env`, permissão `600`, dono root;
- estado, checkpoints, snapshots e logs em `/var/lib/skillupe`;
- limite de CPU (`CPUQuota=150%`), memória (`MemoryHigh=520M`, `MemoryMax=700M`, `MemorySwapMax=1536M`) e prioridade baixa (`Nice=10`, `IOSchedulingClass=idle`);
- logs imediatos (`PYTHONUNBUFFERED=1`) com etapa, contagem e duração em segundos;
- timeout por etapa (`timeout --signal=TERM --kill-after=30s`) e `TimeoutStartSec=2h` no systemd;
- tradução incremental com orçamento por rodada (`--max-new 1500`, `--max-seconds 900`, `--batch-size 16`, `--inter-threads 1`, `--intra-threads 1`, checkpoint atômico a cada `128` textos) e escrita atômica de snapshot;
- publicação no Supabase em streaming com lotes de `100` itens, retry limitado (`3` tentativas com backoff exponencial apenas para erros transitórios `408/429/5xx`/rede) e checkpoint retomável (`push-checkpoint.json`).

## Arquivos

- `run.sh`: instalado em `/usr/local/lib/skillupe-worker/run.sh`.
- `skillupe-worker@.service`: serviço parametrizado por `daily`, `weekly` ou `test`.
- `skillupe-worker-daily.timer`: todos os dias às 06:15 UTC, com atraso aleatório.
- `skillupe-worker-weekly.timer`: domingos às 03:00 UTC, com atraso aleatório.

## Tempos esperados na VM `B2ats v2`

| Etapa | Modo `test` (cache frio / quente) | Modo `daily` (até 25 repos) | Modo `weekly` (até 250 repos) | Timeout rígido |
| :--- | :--- | :--- | :--- | :--- |
| `git_pull` | 2 a 10 s | 2 a 10 s | 2 a 10 s | `120 s` |
| `crawl` | N/A | 2 a 10 min | 10 a 35 min | `1800 s` / `3600 s` |
| `build_snapshot` | 20 a 90 s | 15 a 60 s | 30 a 120 s | `300 s` |
| `translate_en_pt` | até 15 min (orçamento `900 s` / `1.500` novos) / 10 s quente | 10 s a 5 min | até 15 min (incremental via cache) | `1200 s` |
| `supabase_push` | 1 a 4 min (`12.000` itens, lotes de `100`) | 10 a 60 s | 1 a 5 min | `1200 s` |
| `supabase_export` | 15 a 60 s | 15 a 60 s | 15 a 60 s | `600 s` |
| **Total esperado** | **3 a 20 min** (1ª vez) / **2 a 6 min** (cache quente) | **3 a 15 min** | **15 a 55 min** | **`2h` systemd** |

Se uma execução levar mais de 25 minutos no modo `test` ou ficar sem imprimir linhas no `journalctl` por mais de 3 minutos, trate como anomalia (swap thrashing, processo antigo sem `PYTHONUNBUFFERED=1` ou versão antiga do `run.sh`).

## Atualização na VM (após `git pull` em `/opt/skillupe/repo`)

```bash
sudo install -m 0755 /opt/skillupe/repo/packaging/azure-worker/run.sh /usr/local/lib/skillupe-worker/run.sh
sudo install -m 0644 /opt/skillupe/repo/packaging/azure-worker/skillupe-worker@.service /etc/systemd/system/skillupe-worker@.service
sudo systemctl daemon-reload
```

## Diagnóstico rápido

```bash
# Ver etapa atual, contagens e duração em tempo real
sudo journalctl -u 'skillupe-worker@*' -f --no-pager

# Ver status, RAM, swap e tempo de execução do serviço ativo
systemctl status 'skillupe-worker@*' --no-pager
systemctl show 'skillupe-worker@test.service' -p ActiveState -p MemoryCurrent -p MemorySwapCurrent -p MainPID

# Ver árvore de processos do worker e uso de CPU/RAM
ps -u skillupe -o pid,ppid,%cpu,%mem,rss,etime,args

# Ver checkpoint pendente do push (só existe se um push foi interrompido no meio)
sudo cat /var/lib/skillupe/state/push-checkpoint.json 2>/dev/null || echo "Sem checkpoint pendente"

# Ver timers ativos e disparar teste controlado
systemctl list-timers 'skillupe-worker-*'
sudo systemctl start skillupe-worker@test.service
```

## Token do GitHub

O worker funciona sem token, mas a coleta fica limitada pela cota anônima do
GitHub. Defina `GITHUB_TOKEN` em `/etc/skillupe/crawler.env` com um token
refinado, somente leitura e restrito a repositórios públicos. Nunca use token
amplo de conta pessoal no servidor.
