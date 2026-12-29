// Entry: 141f83ea0
// Requested addresses: 141f83ea0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f83ea0(undefined8 param_1,longlong param_2)

{
  int *piVar1;
  longlong *plVar2;
  byte bVar3;
  longlong *plVar4;
  longlong *plVar5;
  code *pcVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  int iVar11;
  ulonglong uVar12;
  undefined1 *puVar13;
  undefined1 auStack_498 [40];
  undefined8 uStack_470;
  undefined8 uStack_468;
  undefined1 *puStack_90;
  undefined1 auStack_88 [32];
  undefined4 auStack_68 [2];
  undefined8 uStack_60;
  longlong *plStack_58;
  undefined4 uStack_50;
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  ulonglong uStack_30;
  
  uStack_30 = _DAT_146061e68 ^ (ulonglong)auStack_68;
  plVar4 = *(longlong **)(param_2 + 0x20);
  uVar12 = 0;
  *(undefined8 *)(param_2 + 0x30) = 0;
  plVar5 = (longlong *)*plVar4;
  *(longlong **)(param_2 + 0x20) = plVar4 + 1;
  *(undefined8 *)(param_2 + 0x38) = 0;
  bVar3 = *(byte *)(plVar4 + 1);
  *(longlong *)(param_2 + 0x20) = (longlong)plVar4 + 9;
  puStack_90 = (undefined1 *)0x141f83f10;
  (**(code **)((ulonglong)bVar3 * 8 + 0x146194490))(*(undefined8 *)(param_2 + 0x18),param_2,0);
  puVar13 = auStack_88;
  if (*(longlong *)(param_2 + 0x38) == 0) {
    puStack_90 = (undefined1 *)0x141f83f38;
    puVar9 = (undefined8 *)FUN_141ca3870(auStack_48,&UNK_144f3f0d8,&UNK_144f3e668,&UNK_144f3f0b8);
    auStack_68[0] = 3;
    uStack_60 = *puVar9;
    plStack_58 = (longlong *)puVar9[1];
    if (plStack_58 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_58 + 1) = (int)plStack_58[1] + 1;
      UNLOCK();
    }
    uStack_50 = *(undefined4 *)(puVar9 + 2);
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_40 + 1;
      lVar10 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        puStack_90 = (undefined1 *)0x141f83f81;
        (**(code **)*plStack_40)(plStack_40);
        LOCK();
        piVar1 = (int *)((longlong)plStack_40 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          puStack_90 = &LAB_141f83f9b;
          (**(code **)(*plStack_40 + 8))(plStack_40,1);
        }
      }
    }
    puStack_90 = (undefined1 *)0x141f83faa;
    FUN_141f7f360(param_1,param_2,auStack_68);
    puVar13 = auStack_88;
    if (plVar5 == (longlong *)0x0) {
      puVar13 = auStack_498;
      *(undefined8 **)(param_2 + 0x38) = &uStack_470;
      uStack_470 = 0;
      uStack_468 = 0;
    }
    else {
      iVar11 = *(int *)((longlong)plVar5 + 0x3c) * (int)plVar5[7];
      if (iVar11 != 0) {
        puStack_90 = (undefined1 *)0x141f83fdc;
        lVar10 = FUN_1443f2050();
        puVar13 = auStack_88 + -lVar10;
        uVar12 = (longlong)auStack_68 + -lVar10 + 0xf & 0xfffffffffffffff0;
      }
      if ((*(uint *)(plVar5 + 8) >> 9 & 1) == 0) {
        pcVar6 = *(code **)(*plVar5 + 0xf8);
        *(undefined8 *)(puVar13 + -8) = 0x141f84018;
        (*pcVar6)(plVar5,uVar12);
        *(ulonglong *)(param_2 + 0x38) = uVar12;
      }
      else {
        *(undefined8 *)(puVar13 + -8) = 0x141f84003;
        func_0x0001443f7460(uVar12,0,(longlong)iVar11);
        *(ulonglong *)(param_2 + 0x38) = uVar12;
      }
    }
    plVar4 = plStack_58;
    if (plStack_58 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_58 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        pcVar6 = *(code **)*plStack_58;
        *(undefined8 *)(puVar13 + -8) = 0x141f84060;
        (*pcVar6)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          pcVar6 = *(code **)(*plVar4 + 8);
          *(undefined1 **)(puVar13 + -8) = &LAB_141f84078;
          (*pcVar6)(plVar4,1);
        }
      }
    }
  }
  uVar7 = *(undefined8 *)(param_2 + 0x38);
  bVar3 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  uVar8 = *(undefined8 *)(param_2 + 0x18);
  pcVar6 = *(code **)((ulonglong)bVar3 * 8 + 0x146194490);
  *(undefined8 *)(puVar13 + -8) = 0x141f84098;
  (*pcVar6)(uVar8,param_2,uVar7);
  if (((uVar12 != 0) && (plVar5 != (longlong *)0x0)) &&
     ((~(byte)((ulonglong)plVar5[8] >> 0x24) & 1) != 0)) {
    pcVar6 = *(code **)(*plVar5 + 0xf0);
    *(undefined1 **)(puVar13 + -8) = &LAB_141f840bf;
    (*pcVar6)(plVar5,uVar12);
  }
  uVar12 = uStack_30 ^ (ulonglong)auStack_68;
  *(undefined8 *)(puVar13 + -8) = 0x141f840cb;
  FUN_1443f1b00(uVar12);
  return;
}


