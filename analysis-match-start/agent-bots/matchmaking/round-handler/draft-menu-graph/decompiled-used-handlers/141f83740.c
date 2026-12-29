// Entry: 141f83740
// Requested addresses: 141f83740
// Status: ok

void FUN_141f83740(longlong param_1,longlong param_2,longlong param_3)

{
  longlong *plVar1;
  int *piVar2;
  undefined4 uVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  int iVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  undefined8 *puVar10;
  longlong lStack_128;
  undefined8 uStack_120;
  undefined4 uStack_118;
  undefined4 *puStack_110;
  undefined4 uStack_108;
  undefined8 *puStack_100;
  undefined8 uStack_f8;
  undefined8 uStack_f0;
  longlong lStack_e8;
  undefined4 auStack_e0 [2];
  undefined8 uStack_d8;
  longlong *plStack_d0;
  undefined4 uStack_c8;
  undefined1 auStack_c0 [8];
  longlong *plStack_b8;
  undefined1 auStack_a8 [8];
  longlong *plStack_a0;
  undefined1 auStack_90 [16];
  undefined1 auStack_80 [24];
  undefined4 uStack_68;
  undefined8 uStack_60;
  undefined1 uStack_40;
  
  plVar4 = (longlong *)**(longlong **)(param_2 + 0x20);
  *(longlong **)(param_2 + 0x20) = *(longlong **)(param_2 + 0x20) + 1;
  *(longlong **)(param_2 + 0x30) = plVar4;
  if (plVar4 == (longlong *)0x0) {
    lStack_128 = 0;
    uStack_120 = 0;
    FUN_140813ba0(&lStack_128,5);
    iVar7 = (int)uStack_120 + 5;
    uStack_120 = CONCAT44(uStack_120._4_4_,iVar7);
    if (uStack_120._4_4_ < iVar7) {
      FUN_1408136b0(&lStack_128);
    }
    FUN_141c6cfd0(lStack_128,&UNK_14451a4a8,10);
  }
  else {
    iVar7 = *(int *)(plVar4[2] + 0x38);
    if ((iVar7 <= *(int *)(*(longlong *)(param_1 + 0x10) + 0x38)) &&
       (*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x10) + 0x30) + (longlong)iVar7 * 8) ==
        plVar4[2] + 0x30)) {
      *(longlong *)(param_2 + 0x38) = *(int *)((longlong)plVar4 + 0x4c) + param_1;
      if (param_3 == 0) {
        return;
      }
                    /* WARNING: Could not recover jumptable at 0x000141f837c5. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar4 + 0xd0))(plVar4,param_3);
      return;
    }
    FUN_141d8d130(plVar4 + 5,&lStack_128);
  }
  puVar8 = (undefined8 *)FUN_141ca4b90(auStack_80,&lStack_128);
  puStack_100 = puVar8;
  uVar9 = FUN_141ca3870(auStack_a8,&UNK_144f3e7b0,&UNK_144f3e668,&UNK_144f3e788);
  puVar10 = (undefined8 *)FUN_141cc5630(auStack_90,uVar9);
  plVar4 = (longlong *)puVar8[1];
  uVar9 = *puVar8;
  uStack_68 = 4;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
  }
  uVar3 = *(undefined4 *)(puVar8 + 2);
  uStack_40 = 1;
  puStack_110 = (undefined4 *)0x0;
  uStack_108 = 1;
  FUN_1408131c0(&puStack_110,1);
  *(undefined8 *)(puStack_110 + 2) = uStack_60;
  *puStack_110 = 4;
  *(undefined1 *)(puStack_110 + 10) = 0;
  *(undefined8 *)(puStack_110 + 4) = uVar9;
  *(longlong **)(puStack_110 + 6) = plVar4;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
  }
  puStack_110[8] = uVar3;
  *(undefined1 *)(puStack_110 + 10) = 1;
  uStack_f0 = *puVar10;
  lStack_e8 = puVar10[1];
  if (lStack_e8 != 0) {
    LOCK();
    *(int *)(lStack_e8 + 8) = *(int *)(lStack_e8 + 8) + 1;
    UNLOCK();
  }
  puVar8 = (undefined8 *)FUN_141ca38d0(auStack_c0,&uStack_f0,&puStack_110);
  plVar5 = (longlong *)puVar8[1];
  uStack_f8 = *puVar8;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
    UNLOCK();
  }
  uStack_118 = *(undefined4 *)(puVar8 + 2);
  if (plStack_b8 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_b8 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_b8)(plStack_b8);
      LOCK();
      piVar2 = (int *)((longlong)plStack_b8 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plStack_b8 + 8))(plStack_b8,1);
      }
    }
  }
  FUN_1408056c0(&puStack_110);
  uStack_40 = 0;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4,1);
      }
    }
  }
  plVar4 = (longlong *)puVar10[1];
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4,1);
      }
    }
  }
  plVar4 = (longlong *)puStack_100[1];
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4,1);
      }
    }
  }
  uStack_d8 = uStack_f8;
  auStack_e0[0] = 3;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
    UNLOCK();
  }
  uStack_c8 = uStack_118;
  plStack_d0 = plVar5;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar4 = plVar5 + 1;
    lVar6 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5,1);
      }
    }
  }
  if (plStack_a0 != (longlong *)0x0) {
    LOCK();
    plVar4 = plStack_a0 + 1;
    lVar6 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_a0)(plStack_a0);
      LOCK();
      piVar2 = (int *)((longlong)plStack_a0 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plStack_a0 + 8))(plStack_a0,1);
      }
    }
  }
  if (lStack_128 != 0) {
    FUN_141ca4720();
  }
  FUN_141f7f360(param_1,param_2,auStack_e0);
  plVar4 = plStack_d0;
  *(undefined8 *)(param_2 + 0x38) = 0;
  if (plStack_d0 != (longlong *)0x0) {
    LOCK();
    plVar5 = plStack_d0 + 1;
    lVar6 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_d0)(plStack_d0);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4,1);
      }
    }
  }
  return;
}


