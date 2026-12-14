class Ptechstack < Formula
  desc "Multi-AI Engineering Workflow CLI & Token Optimization Engine (7+ AI platforms + MCP)"
  homepage "https://trannhatphi.github.io/ptechstack/"
  version "1.6.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-macos-arm64.tar.gz"
      sha256 "67dbf5e1ab9f7c08e50fba5e3a7d44a34f5667ecc627f134131aff6f93f3442a"
    else
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-macos-x86_64.tar.gz"
      sha256 "c29200c0336f8eb910e56e9c368fa9152d9501b56489f210d906ff52846edc71"
    end
  end

  on_linux do
    if Hardware::CPU.intel?
      url "https://github.com/TranNhatPhi/ptechstack/releases/download/v#{version}/ptechstack-linux-x86_64.tar.gz"
      sha256 "5819aef623c8ed735bdad28930e994e6d88d7b9d78aa462aec104cbcd1a9c937"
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
