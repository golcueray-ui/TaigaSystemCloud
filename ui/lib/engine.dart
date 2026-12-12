import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';
import 'package:ffi/ffi.dart';
import 'package:flutter/services.dart';

typedef _Request = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _Release = Void Function(Pointer<Utf8>);

dynamic _call(String json) {
  final lib = DynamicLibrary.open(
    Platform.isWindows
        ? File(
            Platform.resolvedExecutable,
          ).parent.uri.resolve('taiga_lan.dll').toFilePath()
        : 'libtaiga_lan.so',
  );
  final request = lib.lookupFunction<_Request, _Request>('taiga_request');
  final release = lib.lookupFunction<_Release, void Function(Pointer<Utf8>)>(
    'taiga_free',
  );
  final input = json.toNativeUtf8();
  try {
    final output = request(input);
    try {
      final data = jsonDecode(output.toDartString());
      if (data['error'] != null) throw StateError(data['error']);
      return data['result'];
    } finally {
      release(output);
    }
  } finally {
    malloc.free(input);
  }
}

Future<dynamic> command(String op, [Map<String, dynamic> args = const {}]) {
  final input = jsonEncode({...args, 'op': op});
  return Isolate.run(() => _call(input));
}

Future<String?> unlock(
  String relay,
  String mode,
  String password,
  String recovery,
) async {
  if (Platform.isAndroid) {
    const channel = MethodChannel('taiga/platform');
    if (await channel.invokeMethod<bool>('unlock') != true) {
      throw StateError('Android güvenli deposu açılamadı.');
    }
  } else if (!Platform.isWindows) {
    throw UnsupportedError('Windows veya Android gerekli.');
  }
  return await command('start', {
        'relay': relay,
        'mode': mode,
        'password': password,
        'recovery': recovery,
      })
      as String?;
}
