import 'package:flutter/material.dart';

import 'home_shell.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const SovereignChatApp());
}

class SovereignChatApp extends StatelessWidget {
  const SovereignChatApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'SovereignChat',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF1B5E4B)),
        useMaterial3: true,
      ),
      home: const HomeShell(),
    );
  }
}
