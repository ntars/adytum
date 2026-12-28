Name:           adytum
Version:        1.0.0
Release:        1
Summary:        Self-developed MATLAB-compatible scientific computing runtime
License:        MIT
URL:            https://github.com/ntars/adytum
Source0:        adytum-Linux-X64.tar.gz
BuildArch:      x86_64

%description
Self-developed pure-Rust runtime for .m scripts: parser, bytecode VM,
linear algebra, plotting, data I/O and self-developed file formats.

%install
install -D -m 0755 adytum %{buildroot}%{_bindir}/adytum

%files
%{_bindir}/adytum
%license LICENSE
