// Function: FUN_14188ad20
// Entry: 14188ad20
// Status: ok

void FUN_14188ad20(longlong param_1)

{
  byte bVar1;
  longlong lVar2;
  char cVar3;
  undefined8 uVar4;
  byte bVar5;
  ulonglong uVar6;
  byte bVar7;
  
  if ((*(int *)(param_1 + 0x300) != 0) &&
     (*(char *)(**(longlong **)(param_1 + 0x2f8) + 700) == '\0')) {
    bVar1 = *(byte *)(param_1 + 0x2d0);
    uVar6 = (ulonglong)bVar1;
    bVar7 = 0;
    do {
      do {
        bVar5 = (char)uVar6 - 1;
        bVar7 = bVar7 + 1;
        *(byte *)(param_1 + 0x2d0) = bVar5;
        if (*(int *)(param_1 + 0x2c8) <= (int)(uint)bVar5) {
          *(byte *)(param_1 + 0x2d0) = bVar1;
          bVar5 = bVar1;
        }
        uVar6 = (ulonglong)bVar5;
        if (bVar5 == 0) {
          bVar5 = 0;
          goto code_r0x00014188ade3;
        }
      } while (((int)(uint)bVar5 < *(int *)(param_1 + 0x300)) &&
              (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x2f8) + uVar6 * 8) + 0x2a6) != '\0')
              );
      lVar2 = *(longlong *)(param_1 + 0x2c0);
      uVar4 = func_0x0001414ddc50(param_1);
      cVar3 = FUN_1414eccc0(uVar4,1,*(undefined8 *)(lVar2 + uVar6 * 8));
      bVar5 = *(byte *)(param_1 + 0x2d0);
      uVar6 = (ulonglong)bVar5;
    } while (cVar3 == '\0');
code_r0x00014188ade3:
    if (bVar1 != bVar5) {
      FUN_1418946e0(param_1,*(undefined8 *)(*(longlong *)(param_1 + 0x2c0) + (ulonglong)bVar5 * 8));
      FUN_14189b080(param_1,(float)bVar7 * *(float *)(param_1 + 0x2d4));
    }
  }
  return;
}


