# Android target SDK — notas de verificação

Fontes oficiais consultadas em 13/12/2026:

- https://developer.android.com/about/versions/10/behavior-changes-all
  - Android 10 exibe aviso de compatibilidade apenas para apps que targetizam Android 5.1/API 22 ou inferior.
- https://developer.android.com/about/versions/15/behavior-changes-all
  - Android 15 bloqueia instalação de apps com targetSdkVersion abaixo de 24.
- https://developer.android.com/google/play/requirements/target-sdk
  - Target SDK recente melhora segurança e compatibilidade, mas não impede o app de rodar em versões Android anteriores.

O APK RMS verificado declara minSdk 26 e targetSdk 33. Portanto, ele suporta Android 10–15 e não se enquadra no aviso de target API 22 ou inferior. O texto “verifique este app” é uma checagem do Play Protect para instalação fora da Play Store, não a mensagem de target SDK antigo.
