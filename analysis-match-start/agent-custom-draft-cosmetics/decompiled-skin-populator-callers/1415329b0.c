// Function: FUN_1415329b0
// Entry: 1415329b0
// Status: ok

ulonglong * FUN_1415329b0(longlong param_1,ulonglong *param_2,ulonglong param_3)

{
  ulonglong uVar1;
  int iVar2;
  ulonglong *puVar3;
  longlong lVar4;
  int iStackX_1c;
  
  if (*(int *)(param_1 + 0xd0) != *(int *)(param_1 + 0xfc)) {
    iVar2 = func_0x000141d85800(param_3 & 0xffffffff);
    iStackX_1c = (int)(param_3 >> 0x20);
    lVar4 = param_1 + 0x100;
    if (*(longlong *)(param_1 + 0x108) != 0) {
      lVar4 = *(longlong *)(param_1 + 0x108);
    }
    iVar2 = *(int *)(lVar4 + ((longlong)*(int *)(param_1 + 0x110) - 1U &
                             (longlong)(iVar2 + iStackX_1c)) * 4);
    if (iVar2 != -1) {
      do {
        if (*(ulonglong *)((longlong)iVar2 * 0x20 + *(longlong *)(param_1 + 200)) == param_3) {
          if (*(int *)(param_1 + 0xd0) == *(int *)(param_1 + 0xfc)) goto code_r0x000141532ab6;
          iVar2 = func_0x000141d85800(param_3 & 0xffffffff);
          lVar4 = param_1 + 0x100;
          if (*(longlong *)(param_1 + 0x108) != 0) {
            lVar4 = *(longlong *)(param_1 + 0x108);
          }
          iVar2 = *(int *)(lVar4 + ((longlong)*(int *)(param_1 + 0x110) - 1U &
                                   (longlong)(iVar2 + iStackX_1c)) * 4);
          if (iVar2 == -1) goto code_r0x000141532ab6;
          goto code_r0x000141532aa0;
        }
        iVar2 = *(int *)((longlong)iVar2 * 0x20 + 0x18 + *(longlong *)(param_1 + 200));
      } while (iVar2 != -1);
    }
  }
  *param_2 = 0;
  param_2[1] = 0;
  return param_2;
  while (iVar2 = (int)puVar3[3], iVar2 != -1) {
code_r0x000141532aa0:
    puVar3 = (ulonglong *)((longlong)iVar2 * 0x20 + *(longlong *)(param_1 + 200));
    if (*puVar3 == param_3) goto code_r0x000141532ab8;
  }
code_r0x000141532ab6:
  puVar3 = (ulonglong *)0x0;
code_r0x000141532ab8:
  *param_2 = puVar3[1];
  uVar1 = puVar3[2];
  param_2[1] = uVar1;
  if (uVar1 == 0) {
    return param_2;
  }
  *(int *)(uVar1 + 8) = *(int *)(uVar1 + 8) + 1;
  return param_2;
}


