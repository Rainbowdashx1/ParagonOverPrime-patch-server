// Entry: 14144e6e0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14144e6e0(longlong *param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined **ppuVar4;
  undefined1 auStack_108 [32];
  undefined1 uStack_e8;
  undefined4 uStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  undefined8 *puStack_b8;
  int iStack_b0;
  undefined1 auStack_a8 [8];
  undefined8 uStack_a0;
  undefined *puStack_98;
  undefined **ppuStack_88;
  undefined *puStack_78;
  undefined8 uStack_70;
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  undefined *puStack_58;
  undefined **ppuStack_48;
  undefined *puStack_38;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined4 uStack_28;
  undefined4 uStack_24;
  undefined4 uStack_20;
  undefined4 uStack_1c;
  ulonglong uStack_18;
  
  uStack_18 = _DAT_146061e68 ^ (ulonglong)auStack_108;
  FUN_14145da20(param_1,1);
  lVar1 = FUN_1414e04a0(param_1);
  *(undefined1 *)(lVar1 + 0x178) = 5;
  uVar2 = FUN_141445570(param_1);
  FUN_14143c790(uVar2);
  uVar2 = FUN_1414a1d80(param_1);
  FUN_1414bf530(uVar2,2);
  lVar1 = FUN_14361e4a0(param_1,0);
  if (lVar1 != 0) {
    lVar3 = FUN_141adcbd0();
    if ((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
        == lVar3 + 0x30)) goto LAB_14144e77f;
  }
  lVar1 = 0;
LAB_14144e77f:
  uStack_d8 = 0;
  ppuStack_48 = (undefined **)0x0;
  uStack_d0._0_4_ = (undefined4)lVar1;
  uStack_d0._4_4_ = (undefined4)((ulonglong)lVar1 >> 0x20);
  uStack_c8._0_4_ = SUB84(param_1,0);
  uStack_c8._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
  uStack_30 = (undefined4)uStack_d0;
  uStack_2c = uStack_d0._4_4_;
  uStack_28 = (undefined4)uStack_c8;
  uStack_24 = uStack_c8._4_4_;
  puStack_38 = &UNK_1444fa268;
  puStack_58 = &UNK_14143bf00;
  uStack_d0 = lVar1;
  uStack_c8 = param_1;
  lVar1 = (**(code **)(*param_1 + 0x160))(param_1);
  if (*(longlong *)(lVar1 + 0x180) == 0) {
    uVar2 = *(undefined8 *)(lVar1 + 0x368);
  }
  else {
    uVar2 = *(undefined8 *)(*(longlong *)(lVar1 + 0x180) + 0xd0);
  }
  puStack_b8 = (undefined8 *)0x0;
  iStack_b0 = 0;
  FUN_141f88ac0(auStack_a8,0);
  uStack_a0 = 0;
  puStack_98 = puStack_58;
  ppuStack_88 = ppuStack_48;
  ppuStack_48 = (undefined **)0x0;
  uStack_70 = CONCAT44(uStack_2c,uStack_30);
  puStack_78 = puStack_38;
  uStack_68 = uStack_28;
  uStack_64 = uStack_24;
  uStack_60 = uStack_20;
  uStack_5c = uStack_1c;
  puStack_58 = (undefined *)0x0;
  uStack_e0 = 0xbf800000;
  uStack_e8 = 0;
  FUN_1439f21d0(uVar2,&uStack_d8,&puStack_b8,0x3f800000);
  if (puStack_98 != (undefined *)0x0) {
    ppuVar4 = &puStack_78;
    if (ppuStack_88 != (undefined **)0x0) {
      ppuVar4 = ppuStack_88;
    }
    (**(code **)(*ppuVar4 + 0x10))();
  }
  if ((iStack_b0 != 0) && (puStack_b8 != (undefined8 *)0x0)) {
    (**(code **)*puStack_b8)(puStack_b8,0);
    if (puStack_b8 != (undefined8 *)0x0) {
      puStack_b8 = (undefined8 *)FUN_141cb53c0(puStack_b8,0,0);
    }
    iStack_b0 = 0;
  }
  if ((iStack_b0 != 0) && (puStack_b8 != (undefined8 *)0x0)) {
    (**(code **)*puStack_b8)(puStack_b8,0);
    if (puStack_b8 != (undefined8 *)0x0) {
      puStack_b8 = (undefined8 *)FUN_141cb53c0(puStack_b8,0,0);
    }
    iStack_b0 = 0;
  }
  if (puStack_b8 != (undefined8 *)0x0) {
    FUN_141ca4720();
  }
  if (puStack_58 != (undefined *)0x0) {
    ppuVar4 = &puStack_38;
    if (ppuStack_48 != (undefined **)0x0) {
      ppuVar4 = ppuStack_48;
    }
    (**(code **)(*ppuVar4 + 0x10))();
  }
  FUN_1443f1b00(uStack_18 ^ (ulonglong)auStack_108);
  return;
}


