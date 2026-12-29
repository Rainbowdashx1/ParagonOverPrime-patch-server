// Requested: 141caa3f0
// Entry: 141caa3f0
// End: 141caa466
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined * FUN_141caa3f0(void)

{
  longlong unaff_GS_OFFSET;
  
  if (*(int *)(*(longlong *)(*(longlong *)(unaff_GS_OFFSET + 0x58) + (ulonglong)__tls_index * 8) +
              0xf8) < _DAT_146106010) {
    FUN_1443f18d4(&DAT_146106010);
    if (_DAT_146106010 == -1) {
      _DAT_146106000 = 0;
      uRam0000000146106008 = 0;
      FUN_1443f1734(FUN_144459b10);
      FUN_1443f1874(&DAT_146106010);
      return &DAT_146106000;
    }
  }
  return &DAT_146106000;
}

