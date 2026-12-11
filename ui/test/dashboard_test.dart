import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:taiga_system_cloud/main.dart';

void main() {
  for (final width in [360.0, 1280.0]) {
    testWidgets('Açılış ekranı ve tema · $width', (tester) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = Size(width, 780);
      addTearDown(tester.view.resetDevicePixelRatio);
      addTearDown(tester.view.resetPhysicalSize);
      await tester.pumpWidget(const TaigaApp());
      await tester.pumpAndSettle();
      expect(find.text('Developed by TaigaLabs'), findsOneWidget);
      expect(find.text('Bağlantıyı başlat'), findsOneWidget);
      expect(find.text('QR göster'), findsNothing);
      expect(
        find.text('Kişisel Cloud'),
        width > 820 ? findsOneWidget : findsNothing,
      );
      await tester.tap(find.byTooltip('Tema değiştir'));
      await tester.pumpAndSettle();
      expect(
        Theme.of(tester.element(find.byType(Dashboard))).brightness,
        Brightness.light,
      );
      expect(tester.takeException(), isNull);
      await tester.pumpWidget(const SizedBox.shrink());
    });
  }
}
