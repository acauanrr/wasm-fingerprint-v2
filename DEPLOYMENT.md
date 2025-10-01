# 🚀 Guia de Deploy para Produção - Heroku

## 📋 Pré-requisitos

- Conta no Heroku: https://heroku.com
- Heroku CLI instalada: `npm install -g heroku`
- Git configurado no projeto

## 🔐 Variáveis de Ambiente Necessárias

Configure as seguintes variáveis no Heroku antes do deploy:

```bash
# Configuração do Servidor
heroku config:set NODE_ENV=production
heroku config:set PORT=\$PORT  # Automático no Heroku

# Credenciais Admin (OBRIGATÓRIO - MUDE ESTAS!)
heroku config:set ADMIN_USERNAME=seu_usuario_admin
heroku config:set ADMIN_PASSWORD=sua_senha_segura_aqui
heroku config:set ADMIN_TOKEN=seu_token_seguro_aleatorio

# Rate Limiting (Recomendado para produção)
heroku config:set ENABLE_RATE_LIMIT=true
heroku config:set RATE_LIMIT_MAX_REQUESTS=100
heroku config:set RATE_LIMIT_WINDOW_MS=60000

# CORS (Ajuste conforme necessário)
heroku config:set CORS_ORIGIN=*
heroku config:set CORS_CREDENTIALS=true
```

## 📦 Deploy Manual

### 1. Login no Heroku

```bash
heroku login
```

### 2. Criar aplicação Heroku (se ainda não criou)

```bash
heroku create wasm-fingerprint-v2
```

### 3. Configurar variáveis de ambiente

```bash
# IMPORTANTE: Configure suas credenciais admin
heroku config:set ADMIN_USERNAME=admin_seguro
heroku config:set ADMIN_PASSWORD=SenhaForte123!@#
heroku config:set ADMIN_TOKEN=$(openssl rand -hex 32)

# Configurações de produção
heroku config:set NODE_ENV=production
heroku config:set ENABLE_RATE_LIMIT=true
```

### 4. Deploy

```bash
git add .
git commit -m "Deploy to Heroku with production configs"
git push heroku main
```

### 5. Verificar logs

```bash
heroku logs --tail
```

### 6. Abrir aplicação

```bash
heroku open
```

## 🔒 Segurança em Produção

### Credenciais Admin

**⚠️ NUNCA use as credenciais padrão em produção!**

Gere credenciais seguras:

```bash
# Gerar token seguro
heroku config:set ADMIN_TOKEN=$(openssl rand -hex 32)

# Configurar usuário e senha fortes
heroku config:set ADMIN_USERNAME=admin_$(date +%s)
heroku config:set ADMIN_PASSWORD=$(openssl rand -base64 16)

# Ver credenciais configuradas
heroku config:get ADMIN_USERNAME
heroku config:get ADMIN_PASSWORD
heroku config:get ADMIN_TOKEN
```

### Limitar CORS (Recomendado)

Se você sabe o domínio de onde virão as requisições:

```bash
heroku config:set CORS_ORIGIN=https://seu-dominio.com
```

## 📊 Monitoramento

### Ver logs em tempo real

```bash
heroku logs --tail --app wasm-fingerprint-v2
```

### Verificar status da aplicação

```bash
heroku ps --app wasm-fingerprint-v2
```

### Verificar uso de recursos

```bash
heroku info --app wasm-fingerprint-v2
```

## 🐛 Troubleshooting

### Problema: Aplicação não inicia

**Solução:**
```bash
# Verificar logs
heroku logs --tail

# Verificar se PORT está configurado
heroku config:get PORT

# Reiniciar dynos
heroku restart
```

### Problema: Admin login não funciona

**Solução:**
```bash
# Verificar se credenciais estão configuradas
heroku config | grep ADMIN

# Reconfigurar credenciais
heroku config:set ADMIN_USERNAME=novo_usuario
heroku config:set ADMIN_PASSWORD=nova_senha
```

### Problema: Arquivos WASM não carregam

**Solução:**
```bash
# Verificar se arquivos WASM estão no git
git ls-files public/pkg/

# Se não estiverem, adicionar forçadamente
git add -f public/pkg/*.wasm public/pkg/*.js public/pkg/*.d.ts
git commit -m "Add WASM files for Heroku"
git push heroku main
```

### Problema: Rate limit muito restritivo

**Solução:**
```bash
# Aumentar limite de requisições
heroku config:set RATE_LIMIT_MAX_REQUESTS=500

# Ou desabilitar temporariamente
heroku config:set ENABLE_RATE_LIMIT=false
```

## 🔄 Atualizar Deploy

Após fazer alterações no código:

```bash
git add .
git commit -m "Sua mensagem de commit"
git push heroku main
```

## 📱 URLs da Aplicação

Após o deploy bem-sucedido:

- **Homepage**: https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/
- **Admin Login**: https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/admin/login
- **Admin Dashboard**: https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/admin/dashboard
- **API Stats**: https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/api/stats
- **Health Check**: https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/health

## 📝 Checklist Pós-Deploy

- [ ] Verificar se a homepage carrega corretamente
- [ ] Testar coleta de fingerprint
- [ ] Fazer login no admin com as novas credenciais
- [ ] Verificar dashboard admin está mostrando estatísticas
- [ ] Testar download de logs
- [ ] Verificar rate limiting está funcionando (se habilitado)
- [ ] Documentar credenciais admin em local seguro

## 🔧 Configurações Adicionais do Heroku

### Aumentar timeout (se necessário)

```bash
heroku config:set API_TIMEOUT=60000
```

### Configurar dyno size (se necessário mais recursos)

```bash
heroku ps:scale web=1:standard-1x
```

### Adicionar domínio customizado

```bash
heroku domains:add www.seu-dominio.com
```

## 📖 Referências

- [Heroku Node.js Docs](https://devcenter.heroku.com/articles/deploying-nodejs)
- [Heroku Config Vars](https://devcenter.heroku.com/articles/config-vars)
- [Heroku Logs](https://devcenter.heroku.com/articles/logging)

---

## ⚠️ Notas Importantes

1. **Armazenamento**: O Heroku possui filesystem efêmero. Os logs são armazenados em `/data/fingerprints.log` mas serão perdidos em cada deploy. Para produção séria, considere:
   - PostgreSQL addon para persistência
   - Amazon S3 para armazenar logs
   - Redis para cache

2. **Performance**: O dyno gratuito "dorme" após 30 minutos de inatividade. Para produção, considere usar dyno pago.

3. **Backup**: Sempre faça backup dos logs antes de fazer deploy:
   ```bash
   # Baixar logs antes de deploy
   curl https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/admin/logs/download?token=SEU_TOKEN > backup.json
   ```
