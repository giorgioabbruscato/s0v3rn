# SovereignChat Deployment Guide

## Prerequisites

- Docker 20.10+
- Docker Compose 2.0+
- Linux server (Ubuntu 22.04 recommended)
- Public IP address
- Domain name (optional, for TLS)
- 8GB RAM minimum (16GB recommended)
- 100GB SSD storage minimum

## Quick Start (Docker Compose)

### Step 1: Clone Repository
```bash
git clone https://github.com/sovereignchat/server.git
cd sovereignchat/server
```

### Step 2: Generate Node Keys
```bash
docker run --rm -v $(pwd)/config:/config sovereignchat/node:latest generate-keys
# Saves node_id and node_private_key to config/
```

### Step 3: Configure Environment
```bash
cp .env.example .env
# Edit .env with your settings:
# - NODE_ID (from step 2)
# - NODE_PRIVATE_KEY (from step 2)
# - BIND_ADDRESS (your server IP)
# - LOG_LEVEL (info/recommended)
```

### Step 4: Start Services
```bash
docker-compose up -d
# Starts: node, prometheus, grafana
```

### Step 5: Verify Deployment
```bash
docker-compose logs -f node
# Should show: "Node started on 0.0.0.0:8443"
curl https://your-server:8443/health
# Should return: {"status":"healthy"}
```

## Configuration Options

| Variable | Default | Description |
|----------|---------|-------------|
| NODE_ID | auto | Unique node identifier |
| NODE_PRIVATE_KEY | auto | Ed25519 private key |
| BIND_ADDRESS | 0.0.0.0:8443 | API listen address |
| LOG_LEVEL | info | Logging verbosity |
| MAX_CONNECTIONS | 1000 | Concurrent connection limit |
| BANDWIDTH_LIMIT_GB | 1000 | Monthly bandwidth cap |
| SWARM_ASSIGNMENT | hash-based | Swarm assignment algorithm |

## Monitoring

### Prometheus Metrics
- Access at: http://your-server:9090
- Key metrics:
  - `sc_messages_stored_total`
  - `sc_active_connections`
  - `sc_bandwidth_bytes_total`
  - `sc_uptime_seconds`

### Grafana Dashboards
- Access at: http://your-server:3000
- Default credentials: admin / (from .env)
- Pre-configured dashboards included

## Maintenance

### Backup Database
```bash
docker-compose exec node tar -czf /backups/db-$(date +%Y%m%d).tar.gz /app/data
```

### Update Node
```bash
docker-compose pull
docker-compose up -d --force-recreate
```

### Rotate Node Keys (90 days)
```bash
docker-compose down
docker run --rm -v $(pwd)/config:/config sovereignchat/node:latest rotate-keys
docker-compose up -d
```

## Troubleshooting

| Issue | Solution |
|-------|----------|
| Node won't start | Check logs: `docker-compose logs node` |
| High memory usage | Reduce MAX_CONNECTIONS |
| Database corruption | Restore from backup |
| TLS certificate expired | Renew with Let's Encrypt |

## Security Checklist

- [ ] Firewall configured (only 8443, 9443, 10443 open)
- [ ] TLS 1.3 enabled
- [ ] Node keys backed up offline
- [ ] Regular security updates applied
- [ ] Monitoring alerts configured
- [ ] Backup tested (restore procedure verified)

## Support

- Documentation: https://docs.sovereignchat.org
- Issues: https://github.com/sovereignchat/server/issues
- Security reports: security@sovereignchat.org