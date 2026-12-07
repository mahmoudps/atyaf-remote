import 'dart:io';

import 'package:flutter/widgets.dart';
import 'package:path_provider/path_provider.dart';

import '../common.dart';
import '../models/platform_model.dart';

/// Atyaf Remote on Android (AGENTS.md, "Automatic updates"): on start and on resume, at most
/// every 6 h, the Rust side asks the platform for the approved APK, downloads it and checks
/// its SHA-256; then the system installer opens for one tap.
class ClientUpdateObserver with WidgetsBindingObserver {
  static const _interval = Duration(hours: 6);
  static const _checkedAtKey = 'atyaf-client-update-checked-at';
  bool _running = false;

  void start() {
    WidgetsBinding.instance.addObserver(this);
    _check();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) _check();
  }

  Future<void> _check() async {
    final now = DateTime.now().millisecondsSinceEpoch;
    final checkedAt =
        int.tryParse(bind.mainGetLocalOption(key: _checkedAtKey)) ?? 0;
    if (_running || now - checkedAt < _interval.inMilliseconds) return;
    _running = true;
    try {
      await bind.mainSetLocalOption(key: _checkedAtKey, value: '$now');
      // Only the latest download stays; cache/updates/ is the FileProvider's shared folder.
      final dir = Directory('${(await getTemporaryDirectory()).path}/updates');
      if (await dir.exists()) await dir.delete(recursive: true);
      await dir.create(recursive: true);
      final apk = await bind.mainFetchClientUpdate(dir: dir.path);
      if (apk.isNotEmpty) await gFFI.invokeMethod('install_apk', apk);
    } catch (e) {
      debugPrint('client update: $e');
    } finally {
      _running = false;
    }
  }
}
