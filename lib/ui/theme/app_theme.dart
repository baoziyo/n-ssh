import 'package:flutter/material.dart';

class AppTheme {
  static final dark = ThemeData(
    brightness: Brightness.dark,
    scaffoldBackgroundColor: const Color(0xFF1E1E2E),
    colorScheme: ColorScheme.dark(
      primary: const Color(0xFF89B4FA),
      secondary: const Color(0xFFA6E3A1),
      surface: const Color(0xFF313244),
    ),
    appBarTheme: const AppBarTheme(
      backgroundColor: Color(0xFF181825),
    ),
    cardTheme: const CardThemeData(
      color: Color(0xFF313244),
    ),
    dividerColor: const Color(0xFF45475A),
    inputDecorationTheme: InputDecorationTheme(
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8)),
      filled: true,
      fillColor: const Color(0xFF313244),
    ),
    elevatedButtonTheme: ElevatedButtonThemeData(
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFF89B4FA),
        foregroundColor: const Color(0xFF1E1E2E),
      ),
    ),
  );

  static final light = ThemeData(
    brightness: Brightness.light,
    scaffoldBackgroundColor: const Color(0xFFEFF1F5),
    colorScheme: ColorScheme.light(
      primary: const Color(0xFF1E66F5),
      secondary: const Color(0xFF40A02B),
      surface: Colors.white,
    ),
    appBarTheme: const AppBarTheme(
      backgroundColor: Color(0xFFDCE0E8),
      foregroundColor: Color(0xFF4C4F69),
    ),
    cardTheme: const CardThemeData(
      color: Colors.white,
    ),
    dividerColor: const Color(0xFFCCD0DA),
    inputDecorationTheme: InputDecorationTheme(
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8)),
      filled: true,
      fillColor: Colors.white,
    ),
    elevatedButtonTheme: ElevatedButtonThemeData(
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFF1E66F5),
        foregroundColor: Colors.white,
      ),
    ),
  );
}
