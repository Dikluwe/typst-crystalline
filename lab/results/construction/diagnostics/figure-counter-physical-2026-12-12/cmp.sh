cd $(dirname "$0")/cases
V=/repos/Antigravity/typst-crystalline/lab/typst-original/target/release/typst; X=/dev/shm/figoutline-target/debug/typst
run(){ rm -f o.pdf; timeout 120 $1 compile $2 o.pdf >o.err 2>&1; rc=$?; [ $rc -eq 0 ] && pdftotext -layout o.pdf - | tr -s ' \n\f' ' ' || head -2 o.err | tr '\n' ' '; }
for f in ${@:-*.typ}; do v=$(run $V $f); c=$(run $X $f); [ "$v" == "$c" ] && echo "OK  $f: $v" || printf 'DIF %s\n   V: %s\n   C: %s\n' $f "$v" "$c"; done
