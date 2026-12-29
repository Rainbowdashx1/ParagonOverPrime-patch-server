// Entry: 14153fb10
// Requested addresses: 14153fb10
// Status: ok

ulonglong FUN_14153fb10(void)

{
  uint uVar1;
  longlong lVar2;
  ulonglong uVar3;
  
  lVar2 = FUN_14153d080();
  uVar3 = 0;
  if (lVar2 != 0) {
    uVar1 = *(int *)(lVar2 + 0x3d0) - *(int *)(lVar2 + 0x3fc);
    uVar3 = (ulonglong)uVar1;
    if ((int)uVar1 < 1) {
      return CONCAT71((uint7)(uint3)(uVar1 >> 8),1);
    }
  }
  return uVar3 & 0xffffffffffffff00;
}


