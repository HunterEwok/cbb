<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 691423fd4c70 -->
# 不用应用

写给只想用电脑、不使用手机应用来创建和管理 Connect Beyond Borders 群组的人。在本页中，你会在一台电脑上创建群组、添加本地网络中的更多电脑，并设置第二台管理员。

![一台 Linux 电脑持有群组，用八位数字添加 Mac 和 Windows](../images/without-app.svg)

创建群组的电脑会成为群组的**主设备**（在命令行工具中称为 *root*）。[无 root Linux 安装](install.md#without-sudo-rootless)永远不能成为主设备，而 Docker 容器在保管群组密钥之前需要在环境中设置 `CBB_KEYS_IN_FILE=yes`。

## 1. 在电脑上创建群组

选择一台经常开机的电脑（Linux、macOS、Windows 或 FreeBSD），并[安装 Connect Beyond Borders](install.md)。

1. 在该电脑上运行（在 Windows 上，于管理员终端中不带 `sudo` 运行；或在 Mac 应用或托盘应用中点按**创建群组**）：

   ```sh
   sudo cbb new
   ```

2. 保存屏幕上显示的**恢复单**——四行字母和数字以及一个二维码。将其打印或抄写下来，并与你的设备分开存放。

**结果：**这台电脑成为群组的主设备。在配备 Apple 芯片或 T2 芯片的 Mac，或带有 TPM 2.0 的 Linux 或 Windows 电脑上，其密钥存放在安全硬件中。如果两者都没有，则只有在你同意后，密钥才会存放在受保护的文件中（见[密钥与认证](keys.md)）。没有任何地方会保留恢复单的副本——如果这台电脑丢失，它是迁移群组的唯一方式。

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

如果你想从第二台电脑添加设备，请将它设为**管理员**。它接收新设备的数字，由你在主设备上确认该设备。

1. 运行 `cbb status` 查找该电脑的名称或设备 ID。
2. 在主设备上将它设为管理员：

   ```sh
   sudo cbb admin NAME
   ```

   密钥存放在文件中的电脑也可以成为管理员，但任何复制了这些文件的人都能以该管理员的身份操作（[密钥与认证](keys.md#admins-and-attestation)）。

**结果：**`cbb status` 会将第二台电脑列为管理员。

要从它添加设备：

1. 在新电脑上运行 `sudo cbb pair`，它会显示自己的数字。
2. 在管理员上运行 `sudo cbb pair` 并输入这些数字。
3. 在主设备上运行 `sudo cbb pair`。它会说明新设备由谁转发，并询问是否添加。请确认。

如果不想每次都到主设备前操作，请在主设备上运行：

```sh
sudo cbb admin -alone on
```

对每位管理员，它还会再问你一次。你同意某位管理员添加的第一台设备后，之后的设备会自动加入。这样的管理员能打开整个群组的密钥，因此请像保护主设备一样保护它。运行 `sudo cbb admin -ask NAME` 后，主设备会重新询问该管理员添加的设备；运行 `sudo cbb admin -alone off` 后，则会重新询问所有管理员添加的设备。对于密钥存放在文件中的管理员，它每次都会询问。

只有主设备可以移除和重命名设备（`sudo cbb remove NAME`）。

如果主设备将来丢失或损坏，可以使用恢复单将群组移到群组中的另一台电脑：

```sh
sudo cbb recovery -leave LOST-DEVICE
```

然后在提示时输入恢复单上的恢复密钥（如果你将它密封在了 YubiKey 上，则传入 `-yubikey`）。完整步骤见[如果设备丢失或被盗](lost-device.md)。

## 从其他网络加入

[通过中心节点发送的邀请](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)可以添加不在本地网络中的电脑。0.6.3 之后的版本[尚不支持](../bus-joining.md#not-built)：在该版本中，请在电脑连接到本地网络时添加它。
