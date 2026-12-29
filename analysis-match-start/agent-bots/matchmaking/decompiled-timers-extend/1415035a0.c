// Entry: 1415035a0
// Requested addresses: 1415035a0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415035a0(longlong *param_1)

{
  longlong lVar1;
  undefined **ppuVar2;
  undefined8 uVar3;
  undefined1 auStack_f8 [32];
  undefined1 uStack_d8;
  undefined4 uStack_d0;
  undefined8 *puStack_c8;
  int iStack_c0;
  undefined1 auStack_b8 [8];
  undefined8 uStack_b0;
  code *pcStack_a8;
  undefined **ppuStack_98;
  undefined *puStack_88;
  longlong *plStack_80;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  code *pcStack_68;
  undefined **ppuStack_58;
  undefined *puStack_48;
  longlong *plStack_40;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  ulonglong uStack_28;
  
  uStack_28 = _DAT_146061e68 ^ (ulonglong)auStack_f8;
  *(undefined4 *)((longlong)param_1 + 0x2dc) = 1;
  ppuStack_58 = (undefined **)0x0;
  puStack_48 = &UNK_144501cc0;
  pcStack_68 = FUN_1414d3e70;
  plStack_40 = param_1;
  lVar1 = (**(code **)(*param_1 + 0x160))();
  if (*(longlong *)(lVar1 + 0x180) == 0) {
    uVar3 = *(undefined8 *)(lVar1 + 0x368);
  }
  else {
    uVar3 = *(undefined8 *)(*(longlong *)(lVar1 + 0x180) + 0xd0);
  }
  lVar1 = param_1[0x5b];
  puStack_c8 = (undefined8 *)0x0;
  iStack_c0 = 0;
  FUN_141f88ac0(auStack_b8,0);
  uStack_b0 = 0;
  pcStack_a8 = pcStack_68;
  ppuStack_98 = ppuStack_58;
  ppuStack_58 = (undefined **)0x0;
  puStack_88 = puStack_48;
  plStack_80 = plStack_40;
  uStack_78 = uStack_38;
  uStack_74 = uStack_34;
  uStack_70 = uStack_30;
  uStack_6c = uStack_2c;
  pcStack_68 = (code *)0x0;
  uStack_d0 = 0xbf800000;
  uStack_d8 = 1;
  FUN_1439f21d0(uVar3,param_1 + 0x5a,&puStack_c8,(int)lVar1);
  if (pcStack_a8 != (code *)0x0) {
    ppuVar2 = &puStack_88;
    if (ppuStack_98 != (undefined **)0x0) {
      ppuVar2 = ppuStack_98;
    }
    (**(code **)(*ppuVar2 + 0x10))();
  }
  if ((iStack_c0 != 0) && (puStack_c8 != (undefined8 *)0x0)) {
    (**(code **)*puStack_c8)(puStack_c8,0);
    if (puStack_c8 != (undefined8 *)0x0) {
      puStack_c8 = (undefined8 *)FUN_141cb53c0(puStack_c8,0,0);
    }
    iStack_c0 = 0;
  }
  if ((iStack_c0 != 0) && (puStack_c8 != (undefined8 *)0x0)) {
    (**(code **)*puStack_c8)(puStack_c8,0);
    if (puStack_c8 != (undefined8 *)0x0) {
      puStack_c8 = (undefined8 *)FUN_141cb53c0(puStack_c8,0,0);
    }
    iStack_c0 = 0;
  }
  if (puStack_c8 != (undefined8 *)0x0) {
    FUN_141ca4720();
  }
  if (pcStack_68 != (code *)0x0) {
    ppuVar2 = &puStack_48;
    if (ppuStack_58 != (undefined **)0x0) {
      ppuVar2 = ppuStack_58;
    }
    (**(code **)(*ppuVar2 + 0x10))();
  }
  FUN_1443f1b00(uStack_28 ^ (ulonglong)auStack_f8);
  return;
}


