# Built by packaging/build.sh, which prepares the files and passes smog_root,
# smog_version, smog_release and smog_date.

# The binary is already built and stripped.
%global debug_package %{nil}
%global __strip /bin/true
%global use_source_date_epoch_as_buildtime 1
%global clamp_mtime_to_source_date_epoch 1
%global source_date_epoch_from_changelog 0

Name:           smog
Version:        %{smog_version}
Release:        %{smog_release}
Summary:        Secure data erasure for files, folders and block devices
License:        GPL-3.0-only
URL:            https://orbitbits.com/smog

# Only for the window mode, SMOG_USE_GUI=1.
Suggests:       libxkbcommon
Suggests:       libxkbcommon-x11
Suggests:       libwayland-client
Suggests:       libX11
Suggests:       libX11-xcb
Suggests:       libXcursor
Suggests:       libXi

%description
Smog overwrites files and folders before removing them, empties the trash,
overwrites free space and wipes block devices.

The optional window mode (SMOG_USE_GUI=1) needs a Wayland or X11 session and the
suggested libraries.

%install
mkdir -p %{buildroot}
cp -a %{smog_root}/. %{buildroot}/

%files
%dir /usr/share/licenses/smog
%license /usr/share/licenses/smog/LICENSE
%dir /usr/share/doc/smog
%doc /usr/share/doc/smog/*
/usr/bin/smog
/usr/share/man/man1/smog.1*
/usr/share/bash-completion/completions/smog
/usr/share/zsh/site-functions/_smog
/usr/share/fish/vendor_completions.d/smog.fish

%changelog
* %{smog_date} William Canin <hello.williamcanin@gmail.com> - %{smog_version}-%{smog_release}
- See /usr/share/doc/smog/CHANGELOG.md
