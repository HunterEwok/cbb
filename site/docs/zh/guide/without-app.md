<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 676a3ad7ea4b -->
# 不用应用

写给只想用电脑、不使用手机应用来创建和管理 Connect Beyond Borders 群组的人。在本页中，你会在一台电脑上创建群组、添加本地网络中的更多电脑，并设置第二台管理员。

![一台 Linux 电脑持有群组，用八位数字添加 Mac 和 Windows](../images/without-app.svg)

创建群组的电脑会成为群组的**主设备**（在命令行工具中称为 *root*）。[无 root Linux 安装](install.md#without-sudo-rootless)永远不能成为主设备或管理员，而 Docker 容器在保管群组密钥之前需要在环境中设置 `CBB_KEYS_IN_FILE=yes`。

## 1. 在电脑上创建群组

选择一台经常开机的电脑（Linux、macOS、Windows 或 FreeBSD），并[安装 Connect Beyond Borders](install.md)。

1. 在该电脑上运行（在 Windows 上，于管理员终端中不带 `sudo` 运行；或在 Mac 应用或托盘应用中点按**创建群组**）：

   ```sh
   sudo cbb new
   ```

2. 保存屏幕上显示的**恢复单**——四行字母和数字以及一个二维码。将其打印或抄写下来，并与你的设备分开存放。

**结果：**这台电脑成为群组的主设备。在配备 Apple 芯片或 T2 芯片的 Mac，或带有 TPM 2.0 的 Linux 或 Windows 电脑上，其密钥存放在安全硬件中；否则存放在受保护的文件中，`cbb new` 会对此发出警告（见[密钥与认证](keys.md)）。没有任何地方会保留恢复单的副本——如果这台电脑丢失，它是迁移群组的唯一方式。

## 2. 添加本地网络中的电脑

在同一本地网络中的每台其他电脑上安装 Connect Beyond Borders，然后添加它：

1. 在新电脑上显示它的数字：
   - **终端**：运行 `sudo cbb pair`（在 Windows 上，于管理员终端中省略 `sudo`）。
   - **桌面应用**：打开 **CBB**，选择**加入群组**。

   **结果：**新电脑会显示一个二维码和八位数字，有效期 5 分钟。

2. 在主设备上输入它们：
   - **终端**：运行 `sudo cbb pair` 并输入这八位数字。
   - **桌面应用**：点按 **+**，选择**添加设备**，然后输入这八位数字。

3. 主设备会显示新电脑的名称并询问是否添加。请确认。

如果数字不对，两台电脑都会提示。在新电脑上显示新的数字（在终端中按 Enter，或在桌面应用中选择**显示新的数字**），然后输入它们。

**结果：**两台电脑都会确认加入，你的剪贴板会自动同步。在一台电脑上复制文本，在另一台上粘贴以验证（见[快速入门：在一台上复制，在另一台上粘贴](quickstart.md#4-copy-on-one-paste-on-another)）。

## 3. 添加第二台管理员并妥善保管恢复单

将第二台电脑提升为**管理员**，这样在主设备离线时你仍然可以添加和移除设备。请注意，只有直接与主设备配对过的电脑才能被提升为管理员。

1. 运行 `cbb status` 查找该电脑的名称或设备 ID。
2. 在主设备上提升该电脑：

   ```sh
   sudo cbb admin NAME
   ```

   只有密钥存放在 TPM 2.0 或 Secure Enclave 中的电脑才能成为管理员；密钥存放在文件中的电脑仍可以作为中心节点（[密钥与认证](keys.md#admins-and-attestation)）。

**结果：**`cbb status` 会将第二台电脑列为管理员，它可以对普通成员运行 `sudo cbb pair` 和 `sudo cbb remove NAME`。

如果主设备将来丢失或损坏，可以使用恢复单将群组移到群组中的另一台电脑：

```sh
sudo cbb recovery -leave LOST-DEVICE
```

然后在提示时输入恢复单上的恢复密钥（如果你将它密封在了 YubiKey 上，则传入 `-yubikey`）。完整步骤见[如果设备丢失或被盗](lost-device.md)。

## 从其他网络加入

[通过中心节点发送的邀请](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)可以添加不在本地网络中的电脑。0.6.3 之后的版本[尚不支持](../bus-joining.md#not-built)：在该版本中，请在电脑连接到本地网络时添加它。
