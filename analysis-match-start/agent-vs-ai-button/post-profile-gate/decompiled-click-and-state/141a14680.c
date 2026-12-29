// Entry: 141a14680
// Requested addresses: 141a14680
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a14680(longlong param_1)

{
  undefined1 uVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  char cVar6;
  undefined4 uVar7;
  longlong lVar8;
  longlong lVar9;
  undefined **ppuVar10;
  int iVar11;
  undefined1 auStack_d8 [32];
  undefined1 uStack_b8;
  undefined8 uStack_a8;
  int iStack_a0;
  undefined4 uStack_9c;
  undefined8 *puStack_98;
  longlong lStack_90;
  ulonglong uStack_88;
  undefined *puStack_78;
  undefined8 uStack_70;
  undefined **ppuStack_68;
  undefined8 uStack_60;
  undefined *puStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  ulonglong uStack_38;
  
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_d8;
  lVar8 = FUN_1414e04a0();
  if (lVar8 != 0) {
    uVar1 = *(undefined1 *)(lVar8 + 0x178);
    FUN_1414e3d50(lVar8,&lStack_90,uVar1);
    lVar9 = lStack_90;
    puStack_98 = &uStack_a8;
    uStack_a8 = 0;
    iVar11 = (int)uStack_88;
    iStack_a0 = iVar11;
    if (iVar11 == 0) {
      uStack_9c = 0;
    }
    else {
      FUN_1408132f0(&uStack_a8,uStack_88 & 0xffffffff,0);
      func_0x0001443f7454(uStack_a8,lVar9,(longlong)iVar11 * 2);
    }
    lVar9 = FUN_1414e0510(*(undefined8 *)(lVar8 + 0xb0),&uStack_a8,uVar1);
    if (lVar9 != 0) {
      uVar7 = FUN_1414e3fa0(lVar8,uVar1);
      lVar9 = lStack_90;
      puStack_98 = &uStack_a8;
      uStack_a8 = 0;
      iVar11 = (int)uStack_88;
      iStack_a0 = iVar11;
      if (iVar11 == 0) {
        uStack_9c = 0;
      }
      else {
        FUN_1408132f0(&uStack_a8,uStack_88 & 0xffffffff,0);
        func_0x0001443f7454(uStack_a8,lVar9,(longlong)iVar11 * 2);
      }
      uStack_b8 = uVar1;
      cVar6 = FUN_1414ebb60(lVar8,0,uVar7,&uStack_a8);
      if (cVar6 == '\0') {
        lVar8 = *(longlong *)(param_1 + 0x2c0);
        ppuVar10 = (undefined **)(lVar8 + 0x2a0);
        if (*ppuVar10 == (undefined *)0x0) {
          ppuStack_68 = (undefined **)0x0;
          uStack_50 = param_1;
          puStack_58 = &UNK_144bebf88;
          puStack_78 = &UNK_141a05090;
          if (ppuVar10 != &puStack_78) {
            puStack_78 = *ppuVar10;
            uVar2 = *(undefined8 *)(lVar8 + 0x2a8);
            ppuStack_68 = *(undefined ***)(lVar8 + 0x2b0);
            uVar3 = *(undefined8 *)(lVar8 + 0x2b8);
            puStack_58 = *(undefined **)(lVar8 + 0x2c0);
            lVar9 = *(longlong *)(lVar8 + 0x2c8);
            uVar4 = *(undefined8 *)(lVar8 + 0x2d0);
            uVar5 = *(undefined8 *)(lVar8 + 0x2d8);
            *ppuVar10 = &UNK_141a05090;
            *(undefined8 *)(lVar8 + 0x2a8) = uStack_70;
            *(undefined8 *)(lVar8 + 0x2b0) = 0;
            *(undefined8 *)(lVar8 + 0x2b8) = uStack_60;
            uStack_50._0_4_ = (undefined4)param_1;
            uStack_50._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
            *(undefined4 *)(lVar8 + 0x2c0) = 0x44bebf88;
            *(undefined4 *)(lVar8 + 0x2c4) = 1;
            *(undefined4 *)(lVar8 + 0x2c8) = (undefined4)uStack_50;
            *(undefined4 *)(lVar8 + 0x2cc) = uStack_50._4_4_;
            *(undefined8 *)(lVar8 + 0x2d0) = uStack_48;
            *(undefined8 *)(lVar8 + 0x2d8) = uStack_40;
            uStack_50 = lVar9;
            uStack_48 = uVar4;
            uStack_40 = uVar5;
            uStack_70 = uVar2;
            uStack_60 = uVar3;
          }
          if (puStack_78 != (undefined *)0x0) {
            ppuVar10 = &puStack_58;
            if (ppuStack_68 != (undefined **)0x0) {
              ppuVar10 = ppuStack_68;
            }
            (**(code **)(*ppuVar10 + 0x10))();
          }
        }
      }
      else {
        FUN_141b82270(param_1,0,0);
      }
    }
    if (lStack_90 != 0) {
      FUN_141ca4720();
    }
  }
  FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_d8);
  return;
}


