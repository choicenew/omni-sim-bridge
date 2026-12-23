# OmniSIM Bridge Source-Available Noncommercial License
# Copyright (c) 2026 choicenew. All rights reserved.
# See LICENSE in the repository root for full terms.

include $(TOPDIR)/rules.mk

PKG_NAME:=omnisim-daemon
PKG_VERSION:=0.2.0
PKG_RELEASE:=1
PKG_LICENSE:=LicenseRef-OmniSIM-Noncommercial

include $(INCLUDE_DIR)/package.mk

define Package/omnisim-daemon
  SECTION:=net
  CATEGORY:=Network
  TITLE:=OmniSIM Bridge Daemon (Local SIP, Notification Hub, eSIM, VPN)
  URL:=https://github.com/choicenew/omni-sim-bridge
endef

define Package/omnisim-daemon/description
  Lightweight static daemon bridging SIM/eSIM modems, local SIP registrar,
  notification quick-reply hub, and VPN controller APIs on OpenWrt routers.
endef

define Build/Compile
	true
endef

define Package/omnisim-daemon/conffiles
/etc/config/omnisim
/etc/omnisim/state.json
endef

define Package/omnisim-daemon/install
	$(INSTALL_DIR) $(1)/usr/bin
	$(INSTALL_BIN) ./files/omnisim-daemon $(1)/usr/bin/omnisim-daemon
	$(INSTALL_DIR) $(1)/etc/init.d
	$(INSTALL_BIN) ./files/omnisim.init $(1)/etc/init.d/omnisim
	$(INSTALL_DIR) $(1)/etc/config
	$(INSTALL_CONF) ./files/omnisim.config $(1)/etc/config/omnisim
endef

$(eval $(call BuildPackage,omnisim-daemon))
