# Source from bash after bootstrap-linux.sh.
export JAVA_HOME="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/build/toolchain/jdk"
export ANDROID_HOME="${JAVA_HOME%/jdk}/sdk"
export PATH="$JAVA_HOME/bin:$PATH"
