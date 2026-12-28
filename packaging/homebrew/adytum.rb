class Adytum < Formula
  desc "Self-developed MATLAB-compatible scientific computing runtime"
  homepage "https://github.com/ntars/adytum"
  version "1.0.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/ntars/adytum/releases/download/1.0.0/adytum-macOS-ARM64.tar.gz"
    else
      url "https://github.com/ntars/adytum/releases/download/1.0.0/adytum-macOS-X64.tar.gz"
    end
  end
  on_linux do
    url "https://github.com/ntars/adytum/releases/download/1.0.0/adytum-Linux-X64.tar.gz"
  end

  def install
    bin.install "adytum"
    (share/"adytum/stdlib").install Dir["stdlib/*"] if Dir.exist?("stdlib")
    (share/"adytum").install "LICENSE"
  end

  test do
    assert_match "adytum 1.0.0", shell_output("#{bin}/adytum --version")
  end
end
