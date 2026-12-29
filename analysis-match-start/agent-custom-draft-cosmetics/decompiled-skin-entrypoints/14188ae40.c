// Function: FUN_14188ae40
// Entry: 14188ae40
// Status: ok

void FUN_14188ae40(longlong param_1)

{
  byte bVar1;
  longlong lVar2;
  char cVar3;
  undefined8 uVar4;
  byte bVar5;
  uint uVar6;
  ulonglong uVar7;
  
  if ((*(int *)(param_1 + 0x300) != 0) &&
     (*(char *)(**(longlong **)(param_1 + 0x2f8) + 700) == '\0')) {
    bVar1 = *(byte *)(param_1 + 0x2d0);
    uVar7 = (ulonglong)bVar1;
    do {
      do {
        bVar5 = (char)uVar7 + 1;
        uVar7 = (ulonglong)bVar5;
        *(byte *)(param_1 + 0x2d0) = bVar5;
        uVar6 = (uint)bVar5;
        if (*(int *)(param_1 + 0x2c8) <= (int)uVar6) {
          *(byte *)(param_1 + 0x2d0) = bVar1;
          return;
        }
      } while (((int)uVar6 < *(int *)(param_1 + 0x300)) &&
              (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x2f8) + uVar7 * 8) + 0x2a6) != '\0')
              );
      lVar2 = *(longlong *)(param_1 + 0x2c0);
      uVar4 = func_0x0001414ddc50(param_1);
      cVar3 = FUN_1414eccc0(uVar4,1,*(undefined8 *)(lVar2 + (ulonglong)uVar6 * 8));
      bVar5 = *(byte *)(param_1 + 0x2d0);
      uVar7 = (ulonglong)bVar5;
    } while (cVar3 == '\0');
    if (bVar1 != bVar5) {
      FUN_1418946e0(param_1,*(undefined8 *)(*(longlong *)(param_1 + 0x2c0) + (ulonglong)bVar5 * 8));
      FUN_14189b080(param_1);
    }
  }
  return;
}


