# Política de seguridad

[English](SECURITY.md)

Este proyecto todavía no es una aplicación utilizable. Usa solo datos sintéticos y no incluyas credenciales, frases de paso, evidencias reales ni datos personales en los informes.

Para comunicar un problema de seguridad, abre una incidencia con un ejemplo mínimo sintético. Si necesitas contacto privado, solicítalo en una incidencia sin detalles técnicos; una persona responsable podrá organizar un canal. No envíes secretos ni evidencias reales.

IRMind conserva la responsabilidad de la autorización, custodia y firma. Las dependencias nuevas, los cambios de API y la relajación de controles requieren aprobación explícita.

## Tratamiento de la frase de paso

El código experimental de tramas RPC recibe la propiedad de un buffer `zeroize::Zeroizing` y construye la trama con secreto en otro buffer del mismo tipo. Ambos se limpian en las salidas normales y por error. Esto no borra copias que puedan conservar cadenas de JavaScript, el motor del WebView, Tauri, el método de entrada, el sistema operativo, el portapapeles, los buffers de las tuberías del kernel, el área de intercambio, los volcados de memoria o IRMind. La interfaz debe deshabilitar portapapeles e historial y verificar que su sistema de entrada cumple el contrato del motor antes de ofrecer esta opción. El código de tramas todavía no es un cliente completo de aprobaciones.
