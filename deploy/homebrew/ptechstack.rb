class Ptechstack < Formula
  desc "Multi-AI Engineering Workflow CLI & Token Optimization Engine (7+ AI platforms + MCP)"
  homepage "https://trannhatphi.github.io/ptechstack/"
  version "1.4.1"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-macos-arm64.tar.gz"
      sha256 "REPLACE_WITH_MACOS_ARM64_SHA256"
    else
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-macos-x86_64.tar.gz"
      sha256 "REPLACE_WITH_MACOS_X86_64_SHA256"
    end
  end

  on_linux do
    if Hardware::CPU.intel?
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-linux-x86_64.tar.gz"
      sha256 "REPLACE_WITH_LINUX_X86_64_SHA256"
    end
  end

  def install
    bin.install "ptechstack"
    bin.install "ptechstack-api" if File.exist?("ptechstack-api")
    bin.install "ptechstack-worker" if File.exist?("ptechstack-worker")
  end

  test do
    assert_match "ptechstack", shell_output("#{bin}/ptechstack --version")
  end
end
