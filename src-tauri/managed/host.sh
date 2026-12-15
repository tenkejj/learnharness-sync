# Invoked by the native desktop with a fixed operation and sanitized environment.
set -euo pipefail
umask 077
op=$1 worker=$2
fail() { print_error="$1"; printf '%s\n' "$print_error" >&2; exit 1; }
base=${XDG_DATA_HOME:-$HOME/.local/share}/io.github.tenkejj.learnharness-sync/managed
[[ $base == /* && $HOME == /* ]] || fail 'An absolute data directory is required.'
case "$op" in status|seed|launch|recover|bridge|bridge-delay|apply|confirm|qa-populate|qa-extend) ;; *) exit 64 ;; esac
mounts=()
helper=''
qa_root=${4:-}
if [[ $op == qa-populate || $op == qa-extend ]]; then qa_root=${3:-}; else helper=${3:-}; fi
if [[ $op == bridge || $op == bridge-delay || $op == apply || $op == confirm || $op == recover ]]; then
  [[ $helper == /* && -f $helper && ! -L $helper ]] || fail 'Invalid managed bridge launch.'
  if [[ $op == bridge-delay ]]; then [[ ${LEARNHARNESS_SYNC_MANAGED_QA_LOG:-} == 1 ]] || fail 'Managed helper interruption test requires explicit QA mode.'; fi
  mounts=(--ro-bind "$helper" /helper)
fi
if [[ $op == qa-populate || $op == qa-extend ]]; then
  [[ ${LEARNHARNESS_SYNC_MANAGED_QA_LOG:-} == 1 && $qa_root == /* && ! -L $qa_root && -d $qa_root ]] || fail 'Managed capture acceptance assets are unavailable.'
  for asset in tests/learnharness/probe.mjs tests/learnharness/provider.mjs tests/learnharness/managed-manifest.mjs node_modules/playwright/index.mjs build/managed-close-window; do
    [[ -f $qa_root/$asset && ! -L $qa_root/$asset ]] || fail 'Managed capture acceptance assets are incomplete.'
  done
  mounts+=(--ro-bind "$qa_root/tests/learnharness/probe.mjs" /probe.mjs
           --ro-bind "$qa_root/tests/learnharness/provider.mjs" /provider.mjs
           --ro-bind "$qa_root/tests/learnharness/managed-manifest.mjs" /managed-manifest.mjs
           --ro-bind "$qa_root/build/managed-close-window" /close-window
           --ro-bind "$qa_root/node_modules" /node_modules)
fi
release=${LEARNHARNESS_SYNC_VERIFIED_RELEASE:-}
source=${LEARNHARNESS_SYNC_VERIFIED_IMAGE:-}
expected_sha=${LEARNHARNESS_SYNC_VERIFIED_SHA:-}
expected_size=${LEARNHARNESS_SYNC_VERIFIED_SIZE:-}
[[ $release == 061 || $release == 070 || $release == 080 || $release =~ ^v[0-9]+_[0-9]+_[0-9]+$ ]] || fail 'Unsupported verified LearnHarness release.'
[[ $source == /* && -f $source && ! -L $source && -x $source ]] || fail 'Pinned LearnHarness image is unavailable.'
[[ $expected_sha =~ ^[a-f0-9]{64}$ && $expected_size =~ ^[0-9]{8,9}$ ]] || fail 'Invalid verified LearnHarness identity.'
[[ $(stat -c %s "$source") == "$expected_size" ]] || fail 'Pinned LearnHarness image size changed.'
[[ $(sha256sum -- "$source" | cut -c1-64) == "$expected_sha" ]] || fail 'Pinned LearnHarness image digest changed.'
if [[ ! -e $base/slot && $op == status ]]; then echo new; exit; fi
mkdir -p -m 700 -- "$base"
[[ ! -L $base && $(stat -c '%u:%a' "$base") == "$(id -u):700" ]] || fail 'Managed storage is not private.'
[[ $(stat -f -c %T "$base") == btrfs ]] || fail 'Managed profiles require a local Btrfs filesystem.'
# The private parent excludes other host accounts. Namespace UID 1 must be
# able to create its private vault through the directory bind mount.
mkdir -m 733 -- "$base/slot" 2>/dev/null || [[ -d $base/slot ]]
[[ ! -L $base/slot && $(stat -c '%u:%a' "$base/slot") == "$(id -u):733" ]] || fail 'Invalid managed storage entrance.'
displaynum=0
if [[ $op == launch || $op == qa-populate || $op == qa-extend ]]; then
  tmp=$(mktemp -d)
  server=''
  browser_pid=''
  controller_pid=''
  mkdir -m 755 -- "$tmp/display-close"
  cleanup() {
    if [[ -n $browser_pid ]]; then kill "$browser_pid" 2>/dev/null || true; wait "$browser_pid" 2>/dev/null || true; fi
    if [[ -n $controller_pid ]]; then kill "$controller_pid" 2>/dev/null || true; wait "$controller_pid" 2>/dev/null || true; fi
    if [[ -n $server ]]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
    rm -r -- "$tmp"
  }
  # A rootful Xwayland surface is the window seen by Hyprland. Its normal
  # compositor close terminates the display before Electron can exit cleanly.
  # Record only Xwayland exit 0; the subordinate worker may read this receipt,
  # but neither it nor the application can write it.
  run_display() {
    "$@" &
    local child=$!
    local result=0
    trap 'kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; exit 143' TERM INT
    wait "$child" || result=$?
    printf '%s\n' "$result" > "$tmp/display-close/exit.next"
    chmod 644 -- "$tmp/display-close/exit.next"
    mv -T -- "$tmp/display-close/exit.next" "$tmp/display-close/exit"
    if (( result == 0 )); then
      printf 'closed\n' > "$tmp/display-close/normal.next"
      chmod 644 -- "$tmp/display-close/normal.next"
      mv -T -- "$tmp/display-close/normal.next" "$tmp/display-close/normal"
      sync -f "$tmp/display-close"
    else
      exit "$result"
    fi
  }
  trap cleanup EXIT
  cd "$tmp"
  cp -- "$source" appimage
  [[ $(sha256sum appimage | cut -c1-64) == "$expected_sha" ]] || fail 'Private LearnHarness executable differs from the reviewed build.'
  chmod 700 appimage
  ./appimage --appimage-extract >/dev/null
  chmod -R a+rX squashfs-root
  auth=$tmp/display.auth
  cookie=$(mcookie)
  start=$((16#${cookie:0:4} % 100 + 40))
  for offset in {0..99}; do
    rm -f -- "$tmp/display-close/normal" "$tmp/display-close/exit"
    candidate=$(((start + offset - 40) % 100 + 40))
    [[ ! -e /tmp/.X11-unix/X$candidate ]] || continue
    rm -f -- "$auth"
    xauth -q -f "$auth" add ":$candidate" . "$cookie"
    chmod 444 "$auth"
    if [[ -n ${WAYLAND_DISPLAY:-} && -x /usr/bin/Xwayland ]]; then
      # Geometry is only the first size. The compositor can resize the root;
      # the controller below keeps Electron fitted to that changing root.
      run_display Xwayland ":$candidate" -geometry 1120x760 -decorate -hidpi -noreset -nolisten tcp -auth "$auth" >display.log 2>&1 &
    elif [[ -n ${DISPLAY:-} && -x /usr/bin/Xephyr ]]; then
      run_display Xephyr ":$candidate" -screen 1120x760 -resizeable -noreset -nolisten tcp -auth "$auth" >display.log 2>&1 &
    else
      fail 'A Wayland session with Xwayland, or an X11 session with Xephyr, is required.'
    fi
    server=$!
    for _ in {1..120}; do [[ -S /tmp/.X11-unix/X$candidate ]] && break; kill -0 "$server" 2>/dev/null || break; sleep .05; done
    if kill -0 "$server" 2>/dev/null && [[ -S /tmp/.X11-unix/X$candidate ]]; then
      displaynum=$candidate
      printf '%s\n' "$displaynum" >display
      break
    fi
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
    server=''
  done
  [[ $displaynum =~ ^[0-9]+$ && -S /tmp/.X11-unix/X$displaynum ]] || fail 'The private display did not start.'
  controller=${LEARNHARNESS_SYNC_WINDOW_CONTROLLER:-}
  [[ $controller == /* && -x $controller && ! -L $controller ]] || fail 'Managed window controller is unavailable.'
  DISPLAY=":$displaynum" XAUTHORITY="$auth" "$controller" --managed-window-controller "$tmp/window-controller.ready" >window-controller.log 2>&1 &
  controller_pid=$!
  for _ in {1..120}; do
    [[ -f $tmp/window-controller.ready ]] && break
    kill -0 "$controller_pid" 2>/dev/null || break
    sleep .05
  done
  [[ -f $tmp/window-controller.ready ]] && kill -0 "$controller_pid" 2>/dev/null || fail 'Managed window controller did not start.'
  mounts+=(--ro-bind "$tmp/squashfs-root" /app --ro-bind "$auth" /auth --ro-bind "/tmp/.X11-unix/X$displaynum" /display
           --ro-bind "$tmp/display-close" /display-close)
  if [[ $op == launch ]]; then
    # Electron's shell.openExternal calls xdg-open. Give the managed app a
    # single-purpose opener instead of the host session bus or browser profile.
    # The OAuth callback itself uses the shared host loopback network below.
    mkdir -m 755 "$tmp/browser-bin"
    mkfifo "$tmp/browser-request"
    chmod 622 "$tmp/browser-request"
    mkfifo "$tmp/browser-response"
    chmod 644 "$tmp/browser-response"
    : >"$tmp/browser-lock"
    chmod 622 "$tmp/browser-lock"
    cat >"$tmp/browser-bin/url-guard" <<'GUARD'
oauth_url_allowed() {
  [[ $# == 1 && ${#1} -le 4096 && $1 == https://auth.openai.com/api/accounts/authorize\?* ]] || return 1
  [[ $1 != *$'\n'* && $1 != *$'\r'* && $1 != *'#'* ]] || return 1
  local query=${1#*\?} part key value port
  local -a parts=()
  local -A params=()
  IFS='&' read -r -a parts <<< "$query"
  for part in "${parts[@]}"; do
    [[ $part == *=* ]] || return 1
    key=${part%%=*}; value=${part#*=}
    case "$key" in
      client_id|agent_name_hint|ext_agent_host_id|id_token_hint|login_hint|response_type|redirect_uri|scope|resource|state|nonce|code_challenge_method|code_challenge) ;;
      *) return 1 ;;
    esac
    [[ -n $value && ! -v params[$key] ]] || return 1
    params[$key]=$value
  done
  [[ ${params[response_type]:-} == code && ${params[code_challenge_method]:-} == S256 ]] || return 1
  [[ ${params[scope]:-} == openid+profile+email+offline_access+resource.invoke+chatgpt.tokens.use.direct ]] || return 1
  [[ ${params[resource]:-} == https%3A%2F%2Fapi.openai.com%2Fv1 ]] || return 1
  [[ ${params[redirect_uri]:-} =~ ^http%3A%2F%2F127\.0\.0\.1%3A([1-9][0-9]{0,4})%2Fauth%2Fcallback$ ]] || return 1
  port=${BASH_REMATCH[1]}
  (( port <= 65535 )) || return 1
  [[ ${params[state]:-} =~ ^[A-Za-z0-9_-]{32,128}$ && ${params[nonce]:-} =~ ^[A-Za-z0-9_-]{32,128}$ ]] || return 1
  [[ ${params[code_challenge]:-} =~ ^[A-Za-z0-9_-]{43}$ && -n ${params[client_id]:-} ]] || return 1
}
GUARD
    # The outer supervisor owns this file, while Electron runs as mapped UID 1.
    chmod 644 "$tmp/browser-bin/url-guard"
    cat >"$tmp/browser-bin/xdg-open" <<'OPENER'
#!/usr/bin/env bash
set -euo pipefail
source /browser-bin/url-guard || { echo 'The managed browser guard is unavailable. Close LearnHarness and retry.' >&2; exit 1; }
oauth_url_allowed "$@" || { echo 'Managed browser refused an unexpected authorization request. Update LearnHarness Sync before retrying sign-in.' >&2; exit 1; }
exec 9>/browser-lock
flock -w 20 9 || { echo 'The managed browser handoff is busy. Retry sign-in.' >&2; exit 1; }
result=$(timeout 25 bash -c 'printf "%s\n" "$1" >/browser-request; IFS= read -r -t 20 reply </browser-response; printf "%s" "$reply"' opener "$1") || { echo 'The host browser did not respond. Close LearnHarness and retry sign-in.' >&2; exit 1; }
[[ $result == opened ]] || { echo 'The host browser could not open sign-in. Check the default HTTPS browser and retry.' >&2; exit 1; }
OPENER
    chmod 755 "$tmp/browser-bin/xdg-open"
    # Keep one reader open for the entire managed session. Open on the host
    # without forwarding the URL, browser state, or session bus to the app.
    (
      exec 8<>"$tmp/browser-request"
      exec 9<>"$tmp/browser-response"
      source "$tmp/browser-bin/url-guard"
      while IFS= read -r -u 8 target; do
        if oauth_url_allowed "$target"; then
          /usr/bin/xdg-open "$target" 8>&- 9>&- >/dev/null 2>&1 &
          open_pid=$!
          launch_result=opened
          # A browser can keep xdg-open alive for its whole session. Detect
          # immediate launcher failures without terminating a healthy browser.
          for _ in {1..20}; do
            if ! kill -0 "$open_pid" 2>/dev/null; then
              wait "$open_pid" || launch_result=failed
              break
            fi
            sleep .1
          done
          if [[ $launch_result == failed ]]; then
            printf 'The host browser could not open ChatGPT sign-in. Check the default HTTPS browser and retry.\n' >"$tmp/browser-error"
          fi
          printf '%s\n' "$launch_result" >&9
        else
          printf 'Managed browser refused an unexpected authorization request. Update LearnHarness Sync before retrying sign-in.\n' >"$tmp/browser-error"
          printf 'failed\n' >&9
        fi
      done
    ) &
    browser_pid=$!
    mounts+=(--ro-bind "$tmp/browser-bin" /browser-bin --bind "$tmp/browser-request" /browser-request
             --bind "$tmp/browser-response" /browser-response --bind "$tmp/browser-lock" /browser-lock)
  fi
fi
acceptance_env=()
if [[ $op == apply && ${LEARNHARNESS_SYNC_ACCEPTANCE_FAILPOINT:-} == pause-after-apply-switch\
   || $op == apply && ${LEARNHARNESS_SYNC_ACCEPTANCE_FAILPOINT:-} == enospc-after-backup ]]; then
  acceptance_env+=(--setenv LEARNHARNESS_SYNC_ACCEPTANCE_FAILPOINT "${LEARNHARNESS_SYNC_ACCEPTANCE_FAILPOINT}")
fi
# The real managed app needs provider access. Keep the existing isolated
# namespace for helpers and disposable offline QA; only a normal launch sees
# the host network namespace. The inner app still receives no host HOME,
# XDG paths, credential stores or user runtime directory.
network_args=(--unshare-net)
host_network_mounts=()
qa_online=false
if [[ $op == qa-populate || $op == qa-extend ]]; then
  [[ ${LEARNHARNESS_SYNC_MANAGED_QA_ONLINE:-} != 1 || ${LEARNHARNESS_SYNC_MANAGED_QA_LOG:-} == 1 ]] || fail 'Online QA requires disposable acceptance mode.'
  [[ ${LEARNHARNESS_SYNC_MANAGED_QA_ONLINE:-} != 1 ]] || qa_online=true
fi
if [[ $op == launch || $qa_online == true ]]; then
  network_args=()
  for file in /etc/resolv.conf /etc/hosts /etc/nsswitch.conf; do
    [[ -f $file ]] && host_network_mounts+=(--ro-bind "$file" "$file")
  done
  for directory in /etc/ssl /etc/pki; do
    [[ -d $directory ]] && host_network_mounts+=(--ro-bind "$directory" "$directory")
  done
fi
qa_network_env=()
if [[ $qa_online == true ]]; then
  qa_network_env=(--setenv LEARNHARNESS_SYNC_MANAGED_QA_ONLINE 1)
fi
if unshare --user --map-auto --map-root-user --mount --propagation private \
  bwrap --die-with-parent --new-session --unshare-pid "${network_args[@]}" --unshare-ipc --unshare-uts --clearenv \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib /lib64 --symlink usr/bin /bin \
  --dir /etc --ro-bind /etc/fonts /etc/fonts "${host_network_mounts[@]}" --proc /proc --dev /dev --tmpfs /tmp \
  --bind "$base/slot" /slot "${mounts[@]}" --setenv PATH /usr/bin --setenv LANG C.UTF-8 "${acceptance_env[@]}" "${qa_network_env[@]}" \
  setpriv --reuid=1 --regid=1 --clear-groups bash -c "$worker" worker "$op" "$displaynum" "${LEARNHARNESS_SYNC_MANAGED_QA_LOG:-}" "" "$helper" "$qa_root" "$release" "$expected_sha"; then
  if [[ $op == launch && -f $tmp/browser-error ]]; then
    fail "$(cat "$tmp/browser-error")"
  fi
else
  exit $?
fi
