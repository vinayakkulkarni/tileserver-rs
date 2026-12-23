#!/usr/bin/env bash
# Start a PostGIS server that accepts only TLS, for tests/postgis_tls.rs.
#
#   tileserver  password, TLS only
#   certuser    client certificate, TLS only
#   plainuser   password, plaintext only (the sslmode=prefer fallback)
#
# Certificates go to target/postgis-tls. Stop it with:
#   docker rm -f tileserver-postgis-tls
set -euo pipefail
cd "$(dirname "$0")/../.."

name=tileserver-postgis-tls
port="${POSTGIS_TLS_PORT:-55433}"
dir="$PWD/target/postgis-tls"

docker rm -f "$name" >/dev/null 2>&1 || true
rm -rf "$dir"
mkdir -p "$dir"

ca() {
  openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj "/CN=$1" \
    -keyout "$dir/$1.key" -out "$dir/$1.crt" 2>/dev/null
}
# Signed by the CA: <file name> <common name> <extension>
signed() {
  printf '%s\n' "$3" >"$dir/$1.ext"
  openssl req -newkey rsa:2048 -nodes -subj "/CN=$2" \
    -keyout "$dir/$1.key" -out "$dir/$1.csr" 2>/dev/null
  openssl x509 -req -days 30 -in "$dir/$1.csr" -CA "$dir/ca.crt" -CAkey "$dir/ca.key" \
    -CAcreateserial -extfile "$dir/$1.ext" -out "$dir/$1.crt" 2>/dev/null
}
ca ca
ca other-ca
signed server localhost 'subjectAltName=DNS:localhost'
signed client certuser 'basicConstraints=CA:FALSE'

cat >"$dir/pg_hba.conf" <<'EOF'
local     all all           trust
hostssl   all tileserver all scram-sha-256
hostssl   all certuser   all cert
hostnossl all plainuser  all scram-sha-256
EOF
cat >"$dir/users.sql" <<'EOF'
CREATE ROLE certuser LOGIN;
CREATE ROLE plainuser LOGIN PASSWORD 'plainuser';
EOF
chmod -R a+rX "$dir"

# PostgreSQL refuses a key that another user owns, so copy it first.
docker run -d --name "$name" --platform linux/amd64 -p "127.0.0.1:$port:5432" \
  -e POSTGRES_USER=tileserver -e POSTGRES_PASSWORD=tileserver -e POSTGRES_DB=tiles \
  -v "$dir:/tls:ro" \
  -v "$dir/users.sql:/docker-entrypoint-initdb.d/20-users.sql:ro" \
  -v "$PWD/benchmarks/postgres/init.sql:/docker-entrypoint-initdb.d/21-init.sql:ro" \
  -v "$PWD/benchmarks/postgres/init-ogc.sql:/docker-entrypoint-initdb.d/22-init-ogc.sql:ro" \
  --entrypoint bash postgis/postgis:17-3.5 -c '
    install -o postgres -g postgres -m 600 /tls/server.key /tls/server.crt /tls/ca.crt /var/lib/postgresql/
    exec docker-entrypoint.sh postgres -c ssl=on -c hba_file=/tls/pg_hba.conf \
      -c ssl_cert_file=/var/lib/postgresql/server.crt \
      -c ssl_key_file=/var/lib/postgresql/server.key \
      -c ssl_ca_file=/var/lib/postgresql/ca.crt' >/dev/null

# The first start loads the fixtures on a socket-only server; TCP answers after.
for _ in $(seq 1 90); do
  if docker exec "$name" pg_isready -q -h localhost -U tileserver -d tiles; then
    echo "PostGIS with TLS is ready on port $port"
    exit 0
  fi
  sleep 2
done
docker logs --tail 50 "$name"
echo "PostGIS with TLS did not start" >&2
exit 1
