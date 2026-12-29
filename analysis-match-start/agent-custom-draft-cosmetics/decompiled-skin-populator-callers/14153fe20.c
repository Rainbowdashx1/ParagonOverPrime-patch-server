// Function: FUN_14153fe20
// Entry: 14153fe20
// Status: ok

undefined8 FUN_14153fe20(undefined8 param_1,undefined8 param_2)

{
  uint uVar1;
  int iVar2;
  ulonglong uVar3;
  longlong lVar4;
  undefined8 uVar5;
  longlong lVar6;
  ulonglong *puVar7;
  int iStackX_14;
  ulonglong auStackX_18 [2];
  
  uVar5 = FUN_141536060();
  FUN_141535380(uVar5,auStackX_18,param_2);
  lVar6 = FUN_141536060(param_1);
  uVar3 = (ulonglong)*(uint *)(lVar6 + 0x30);
  if (*(uint *)(lVar6 + 0x30) != *(uint *)(lVar6 + 0x5c)) {
    iVar2 = func_0x000141d85800(auStackX_18[0] & 0xffffffff);
    iStackX_14 = (int)(auStackX_18[0] >> 0x20);
    lVar4 = lVar6 + 0x60;
    if (*(longlong *)(lVar6 + 0x68) != 0) {
      lVar4 = *(longlong *)(lVar6 + 0x68);
    }
    uVar1 = *(uint *)(lVar4 + ((longlong)*(int *)(lVar6 + 0x70) - 1U &
                              (longlong)(iVar2 + iStackX_14)) * 4);
    uVar3 = (ulonglong)uVar1;
    if (uVar1 != 0xffffffff) {
      do {
        lVar4 = (longlong)(int)uVar3 * 0x1c;
        if (*(ulonglong *)(lVar4 + *(longlong *)(lVar6 + 0x28)) == auStackX_18[0]) {
          uVar3 = (ulonglong)*(uint *)(lVar6 + 0x30);
          if (*(uint *)(lVar6 + 0x30) == *(uint *)(lVar6 + 0x5c)) goto code_r0x00014153f0d7;
          iVar2 = func_0x000141d85800(auStackX_18[0] & 0xffffffff);
          lVar4 = lVar6 + 0x60;
          if (*(longlong *)(lVar6 + 0x68) != 0) {
            lVar4 = *(longlong *)(lVar6 + 0x68);
          }
          uVar1 = *(uint *)(lVar4 + ((longlong)*(int *)(lVar6 + 0x70) - 1U &
                                    (longlong)(iVar2 + iStackX_14)) * 4);
          uVar3 = (ulonglong)uVar1;
          if (uVar1 == 0xffffffff) goto code_r0x00014153f0d7;
          goto code_r0x00014153f0c0;
        }
        uVar1 = *(uint *)(lVar4 + 0x14 + *(longlong *)(lVar6 + 0x28));
        uVar3 = (ulonglong)uVar1;
      } while (uVar1 != 0xffffffff);
    }
  }
  return CONCAT71((int7)(uVar3 >> 8),1);
  while (uVar3 = (ulonglong)*(uint *)((longlong)puVar7 + 0x14),
        *(uint *)((longlong)puVar7 + 0x14) != 0xffffffff) {
code_r0x00014153f0c0:
    puVar7 = (ulonglong *)((longlong)(int)uVar3 * 0x1c + *(longlong *)(lVar6 + 0x28));
    if (*puVar7 == auStackX_18[0]) goto code_r0x00014153f0d9;
  }
code_r0x00014153f0d7:
  puVar7 = (ulonglong *)0x0;
code_r0x00014153f0d9:
  return CONCAT71((int7)(uVar3 >> 8),*(char *)((longlong)puVar7 + 0x11) == '\0');
}


