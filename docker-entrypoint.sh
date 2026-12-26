#!/bin/sh
# x86-64-v3 si le processeur a ses instructions, sinon x86-64-v2 : un hôte qui
# changerait de processeur ferait planter la v3 (instruction illégale) au démarrage.
for f in avx2 bmi1 bmi2 fma movbe abm f16c; do
    grep -qw "$f" /proc/cpuinfo || { echo "docker-entrypoint: $f absent de /proc/cpuinfo, repli x86-64-v2" >&2; exec linkx-server-v2; }
done
exec linkx-server-v3
