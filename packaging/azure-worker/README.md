# Worker do catálogo no Azure

Configuração usada pelo worker contínuo do Skillupe em uma máquina virtual
Ubuntu pequena já existente na assinatura Azure para estudantes. A máquina
também mantém serviços pessoais do mantenedor, então o worker roda isolado:

- usuário de sistema `skillupe`, sem shell de entrada;
- repositório privado clonado com chave de implantação somente leitura;
- segredos somente em `/etc/skillupe/crawler.env`, permissão `600`, dono root;
- código em `/opt/skillupe/repo`;
- estado, snapshots e logs em `/var/lib/skillupe`;
- troca de 2 GiB para máquinas com 1 GiB de memória;
- limite de CPU, memória e prioridade baixa para não prejudicar os demais serviços;
- coleta diária de alterações dos últimos 2 dias;
- coleta semanal ampla;
- publicação no Supabase somente após validar `SHA256SUMS`;
- exportação somente leitura após publicar, para conferir o total no banco.

## Arquivos

- `run.sh`: executado como `/usr/local/lib/skillupe-worker/run.sh`.
- `skillupe-worker@.service`: serviço parametrizado por `daily`, `weekly` ou `test`.
- `skillupe-worker-daily.timer`: todos os dias às 06:15 UTC, com atraso aleatório.
- `skillupe-worker-weekly.timer`: domingos às 03:00 UTC, com atraso aleatório.

## Token do GitHub

O worker funciona sem token, mas a coleta fica limitada pela cota anônima do
GitHub. Para a coleta final maior, defina `GITHUB_TOKEN` no arquivo privado de
ambiente com um token refinado, somente leitura e restrito a repositórios
públicos. Nunca use o token amplo da conta pessoal no servidor.

## Conferência

```bash
systemctl list-timers 'skillupe-worker-*'
sudo journalctl -u 'skillupe-worker@*' -n 100 --no-pager
sudo systemctl start skillupe-worker@test.service
```

O modo `test` reconstrói o snapshot embutido com conectores e mods atuais,
publica no Supabase e valida a exportação somente leitura.
