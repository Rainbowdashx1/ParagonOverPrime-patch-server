// Function: FUN_141674550
// Entry: 141674550
// Status: ok

undefined4 FUN_141674550(longlong param_1,ulonglong param_2)

{
  char cVar1;
  uint uVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  byte *pbVar7;
  int iVar8;
  uint uVar9;
  byte bVar10;
  
  lVar4 = *(longlong *)(param_1 + 0xa8);
  if (lVar4 == 0) {
    lVar4 = FUN_1434d1aa0();
  }
  lVar4 = FUN_1415c9740(lVar4);
  bVar10 = (byte)param_2;
  if (bVar10 == 0xf) {
    return 1;
  }
  if (bVar10 == 0x14) {
    if (lVar4 == 0) goto DAT_1416745d9;
    if (*(char *)(lVar4 + 0x100) == '\x01') {
      return 1;
    }
  }
  else {
    if ((bVar10 < 0x2e) && ((0x200802000000U >> (param_2 & 0x3f) & 1) != 0)) {
      return 2;
    }
    if (lVar4 == 0) goto DAT_1416745d9;
  }
  if ((*(char *)(lVar4 + 200) == '\b') && ((byte)(bVar10 - 0x14) < 0x33)) {
    return 1;
  }
DAT_1416745d9:
  plVar5 = (longlong *)FUN_141b237f0();
  lVar4 = plVar5[0x23];
  if (lVar4 == 0) {
    (**(code **)(*plVar5 + 0x3a0))(plVar5);
    lVar4 = plVar5[0x23];
    if (lVar4 == 0) {
      return 0;
    }
  }
  iVar3 = *(int *)(lVar4 + 0xc);
  if (iVar3 < iRam00000001461958d4) {
    uVar9 = iVar3 >> 0x1f & 0xffff;
    uVar2 = iVar3 + uVar9;
    lVar6 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
            (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
  }
  else {
    lVar6 = 0;
  }
  if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
    cVar1 = FUN_14168afc0(param_1);
    if (cVar1 == '\0') {
      if (*(int *)(lVar4 + 0x268) != *(int *)(lVar4 + 0x294)) {
        lVar6 = lVar4 + 0x298;
        if (*(longlong *)(lVar4 + 0x2a0) != 0) {
          lVar6 = *(longlong *)(lVar4 + 0x2a0);
        }
        iVar3 = *(int *)(lVar6 + ((longlong)*(int *)(lVar4 + 0x2a8) - 1U & param_2 & 0xff) * 4);
        if (iVar3 != -1) {
          lVar4 = *(longlong *)(lVar4 + 0x260);
          iVar8 = iVar3;
          do {
            if (*(byte *)(lVar4 + (longlong)iVar8 * 0x10) == bVar10) goto code_r0x000141674760;
            iVar8 = *(int *)(lVar4 + 8 + (longlong)iVar8 * 0x10);
          } while (iVar8 != -1);
        }
      }
    }
    else if (*(int *)(lVar4 + 0x2b8) != *(int *)(lVar4 + 0x2e4)) {
      lVar6 = lVar4 + 0x2e8;
      if (*(longlong *)(lVar4 + 0x2f0) != 0) {
        lVar6 = *(longlong *)(lVar4 + 0x2f0);
      }
      iVar3 = *(int *)(lVar6 + ((longlong)*(int *)(lVar4 + 0x2f8) - 1U & param_2 & 0xff) * 4);
      if (iVar3 != -1) {
        lVar4 = *(longlong *)(lVar4 + 0x2b0);
        iVar8 = iVar3;
        do {
          if (*(byte *)(lVar4 + (longlong)iVar8 * 0x10) == bVar10) goto DAT_1416746e0;
          iVar8 = *(int *)(lVar4 + 8 + (longlong)iVar8 * 0x10);
        } while (iVar8 != -1);
      }
    }
  }
  return 0;
code_r0x000141674760:
  while (pbVar7 = (byte *)((longlong)iVar3 * 0x10 + lVar4), *pbVar7 != bVar10) {
    iVar3 = *(int *)(pbVar7 + 8);
    if (iVar3 == -1) {
      return uRam0000000000000004;
    }
  }
  goto code_r0x00014167477d;
DAT_1416746e0:
  while (pbVar7 = (byte *)((longlong)iVar3 * 0x10 + lVar4), *pbVar7 != bVar10) {
    iVar3 = *(int *)(pbVar7 + 8);
    if (iVar3 == -1) {
      return uRam0000000000000004;
    }
  }
code_r0x00014167477d:
  return *(undefined4 *)(pbVar7 + 4);
}


