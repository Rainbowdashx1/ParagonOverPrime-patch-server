// Entry: 141503040
// Requested addresses: 141503040
// Status: ok

void FUN_141503040(longlong *param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  undefined8 *puVar7;
  longlong lVar8;
  longlong lVar9;
  char *pcVar10;
  int iVar11;
  undefined1 auStack_158 [32];
  undefined2 uStack_138;
  undefined8 *puStack_128;
  int iStack_120;
  undefined4 uStack_11c;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined8 **ppuStack_108;
  longlong lStack_100;
  int iStack_f8;
  undefined4 uStack_f4;
  undefined4 uStack_f0;
  undefined4 *puStack_e8;
  int iStack_e0;
  longlong lStack_d8;
  int iStack_d0;
  undefined4 uStack_cc;
  undefined8 uStack_c8;
  longlong lStack_c0;
  undefined8 uStack_b8;
  longlong *plStack_b0;
  undefined4 uStack_a8;
  undefined1 auStack_a0 [16];
  undefined1 auStack_90 [8];
  longlong *plStack_88;
  undefined1 auStack_78 [8];
  longlong *plStack_70;
  undefined4 auStack_60 [2];
  longlong lStack_58;
  undefined8 uStack_50;
  longlong lStack_48;
  undefined4 uStack_40;
  char cStack_38;
  ulonglong uStack_30;
  
  uStack_30 = DAT_146061e68 ^ (ulonglong)auStack_158;
  uStack_f0 = 0;
  puStack_128 = &uStack_118;
  iVar11 = *(int *)((longlong)param_1 + 0x2dc);
  *(int *)((longlong)param_1 + 0x2dc) = iVar11 + 1;
  uStack_118 = 0;
  uStack_110 = 0;
  FUN_140813ba0(&uStack_118,0x1c);
  iVar4 = (int)uStack_110 + 0x1c;
  uStack_110 = CONCAT44(uStack_110._4_4_,iVar4);
  if (uStack_110._4_4_ < iVar4) {
    FUN_1408136b0(&uStack_118);
  }
  uStack_138 = 0x3f;
  FUN_1408b88b0(uStack_118,0x1c,&UNK_144b7e2e8);
  uVar5 = FUN_141a5c230(auStack_78,&uStack_118);
  puVar6 = (undefined8 *)FUN_141cc5630(auStack_a0,uVar5);
  auStack_60[0] = 0;
  cStack_38 = '\0';
  puStack_e8 = (undefined4 *)0x0;
  iStack_e0 = 1;
  puStack_128 = puVar6;
  lStack_58 = (longlong)iVar11;
  FUN_1408131c0(&puStack_e8,1);
  *puStack_e8 = auStack_60[0];
  *(longlong *)(puStack_e8 + 2) = lStack_58;
  *(longlong *)(puStack_e8 + 2) = lStack_58;
  puStack_e8[2] = (undefined4)lStack_58;
  *(longlong *)(puStack_e8 + 2) = lStack_58;
  *(undefined1 *)(puStack_e8 + 10) = 0;
  if (cStack_38 != '\0') {
    *(undefined8 *)(puStack_e8 + 4) = uStack_50;
    *(longlong *)(puStack_e8 + 6) = lStack_48;
    if (lStack_48 != 0) {
      LOCK();
      *(int *)(lStack_48 + 8) = *(int *)(lStack_48 + 8) + 1;
      UNLOCK();
    }
    puStack_e8[8] = uStack_40;
    *(undefined1 *)(puStack_e8 + 10) = 1;
  }
  uStack_c8 = *puVar6;
  lStack_c0 = puVar6[1];
  if (lStack_c0 != 0) {
    LOCK();
    *(int *)(lStack_c0 + 8) = *(int *)(lStack_c0 + 8) + 1;
    UNLOCK();
  }
  puVar7 = (undefined8 *)FUN_141ca38d0(auStack_90,&uStack_c8,&puStack_e8);
  uStack_b8 = *puVar7;
  plStack_b0 = (longlong *)puVar7[1];
  if (plStack_b0 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_b0 + 1) = (int)plStack_b0[1] + 1;
    UNLOCK();
  }
  uStack_a8 = *(undefined4 *)(puVar7 + 2);
  uStack_f0 = 1;
  if (plStack_88 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_88 + 1;
    lVar8 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_88)(plStack_88);
      LOCK();
      piVar1 = (int *)((longlong)plStack_88 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plStack_88 + 8))(plStack_88,1);
      }
    }
  }
  if (iStack_e0 != 0) {
    pcVar10 = (char *)(puStack_e8 + 10);
    iVar11 = iStack_e0;
    do {
      if (*pcVar10 != '\0') {
        *pcVar10 = '\0';
        plVar3 = *(longlong **)(pcVar10 + -0x10);
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar3 + 1;
          lVar8 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3,1);
            }
          }
        }
      }
      pcVar10 = pcVar10 + 0x30;
      iVar11 = iVar11 + -1;
    } while (iVar11 != 0);
  }
  if (puStack_e8 != (undefined4 *)0x0) {
    FUN_141ca4720();
  }
  FUN_1443f2164(auStack_60,0x30,1,FUN_140805ba0);
  plVar3 = (longlong *)puVar6[1];
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar3 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3,1);
      }
    }
  }
  puVar6 = (undefined8 *)FUN_141cc0d30(&uStack_b8);
  ppuStack_108 = (undefined8 **)&lStack_100;
  lStack_100 = 0;
  iStack_f8 = *(int *)(puVar6 + 1);
  lVar8 = (longlong)iStack_f8;
  uVar5 = *puVar6;
  if (iStack_f8 == 0) {
    uStack_f4 = 0;
  }
  else {
    FUN_1408132f0(&lStack_100,iStack_f8,0);
    memcpy(lStack_100,uVar5,lVar8 * 2);
  }
  plVar3 = plStack_b0;
  if (plStack_b0 != (longlong *)0x0) {
    LOCK();
    plVar2 = plStack_b0 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_b0)(plStack_b0);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3,1);
      }
    }
  }
  if (plStack_70 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_70 + 1;
    lVar8 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_70)(plStack_70);
      LOCK();
      piVar1 = (int *)((longlong)plStack_70 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plStack_70 + 8))(plStack_70,1);
      }
    }
  }
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  FUN_141a6e0c0(uVar5,&lStack_100);
  lVar8 = lStack_100;
  ppuStack_108 = &puStack_128;
  puStack_128 = (undefined8 *)0x0;
  lVar9 = (longlong)iStack_f8;
  iStack_120 = iStack_f8;
  if (iStack_f8 == 0) {
    uStack_11c = 0;
  }
  else {
    FUN_1408132f0(&puStack_128,iStack_f8,0);
    memcpy(puStack_128,lVar8,lVar9 * 2);
  }
  iVar11 = iStack_120;
  puVar6 = puStack_128;
  ppuStack_108 = &puStack_128;
  lStack_d8 = 0;
  uStack_cc = 0;
  iStack_d0 = iStack_120;
  if (iStack_120 == 0) {
    uStack_cc = 0;
  }
  else {
    FUN_1408132f0(&lStack_d8,iStack_120,0);
    memcpy(lStack_d8,puVar6,(longlong)iVar11 * 2);
  }
  FUN_140be68a0(param_1 + 0x2d,&lStack_d8);
  if (lStack_d8 != 0) {
    FUN_141ca4720();
  }
  if (puStack_128 != (undefined8 *)0x0) {
    FUN_141ca4720();
  }
  if (lStack_100 != 0) {
    FUN_141ca4720();
  }
  FUN_1443f1b00(uStack_30 ^ (ulonglong)auStack_158);
  return;
}


