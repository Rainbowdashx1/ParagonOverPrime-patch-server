// Entry: 1414e24a0
// Requested addresses: 1414e24a0
// Status: ok

undefined4 FUN_1414e24a0(longlong param_1,longlong *param_2)

{
  undefined4 *puVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  longlong *plVar5;
  undefined4 *puVar6;
  longlong lVar7;
  longlong lVar8;
  bool bVar9;
  longlong lStack_48;
  int iStack_40;
  undefined4 uStack_3c;
  longlong lStack_38;
  int iStack_30;
  undefined4 uStack_2c;
  
  plVar5 = (longlong *)(param_1 + 0xf8);
  if (1 < (int)param_2[1]) {
    plVar5 = param_2;
  }
  lStack_38 = 0;
  iStack_30 = (int)plVar5[1];
  lVar8 = (longlong)iStack_30;
  lVar7 = *plVar5;
  if (iStack_30 == 0) {
    uStack_2c = 0;
    iVar4 = 0;
  }
  else {
    FUN_1408132f0(&lStack_38,iStack_30,0);
    func_0x0001443f7454(lStack_38,lVar7,lVar8 * 2);
    iVar4 = iStack_30;
  }
  lVar7 = lStack_38;
  if (1 < iVar4) {
    lStack_48 = 0;
    iStack_40 = iVar4;
    if (iVar4 == 0) {
      uStack_3c = 0;
    }
    else {
      FUN_1408132f0(&lStack_48,iVar4,0);
      func_0x0001443f7454(lStack_48,lVar7,(longlong)iVar4 * 2);
    }
    puVar6 = *(undefined4 **)(*(longlong *)(param_1 + 0xb0) + 0x10);
    puVar1 = puVar6 + (longlong)*(int *)(*(longlong *)(param_1 + 0xb0) + 0x18) * 10;
    lVar7 = lStack_48;
    iVar4 = iStack_40;
    for (; puVar6 != puVar1; puVar6 = puVar6 + 10) {
      iVar2 = puVar6[4];
      if (iVar2 == iVar4) {
        if (1 < iVar2) {
          iVar4 = func_0x000141c73aa0(*(undefined8 *)(puVar6 + 2),lVar7);
          bVar9 = iVar4 == 0;
          lVar7 = lStack_48;
          iVar4 = iStack_40;
          goto LAB_1414e25aa;
        }
LAB_1414e25f8:
        if (lVar7 != 0) {
          FUN_141ca4720(lVar7);
        }
        if (puVar6 != (undefined4 *)0x0) {
          uVar3 = *puVar6;
          if (lStack_38 != 0) {
            FUN_141ca4720();
          }
          if (*param_2 != 0) {
            FUN_141ca4720();
          }
          return uVar3;
        }
        goto LAB_1414e25c8;
      }
      bVar9 = iVar2 + iVar4 == 1;
LAB_1414e25aa:
      if (bVar9) goto LAB_1414e25f8;
    }
    if (lVar7 != 0) {
      FUN_141ca4720(lVar7);
    }
  }
LAB_1414e25c8:
  if (lStack_38 != 0) {
    FUN_141ca4720();
  }
  if (*param_2 != 0) {
    FUN_141ca4720();
  }
  return 0;
}


