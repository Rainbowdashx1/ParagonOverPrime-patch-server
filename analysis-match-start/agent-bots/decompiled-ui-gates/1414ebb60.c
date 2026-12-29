// Entry: 1414ebb60
// Requested addresses: 1414ec0ce
// Status: ok

undefined8
FUN_1414ebb60(longlong param_1,undefined1 param_2,undefined4 param_3,longlong *param_4,char param_5)

{
  int *piVar1;
  longlong *plVar2;
  short sVar3;
  short sVar4;
  char cVar5;
  longlong lVar6;
  longlong *plVar7;
  short *psVar8;
  undefined8 uVar9;
  undefined8 *puVar10;
  longlong lVar11;
  int iVar12;
  undefined4 uVar13;
  bool bVar14;
  float fVar15;
  undefined4 in_stack_fffffffffffffee8;
  undefined2 uVar16;
  undefined8 auStack_108 [2];
  undefined8 *puStack_f8;
  undefined8 uStack_f0;
  undefined8 uStack_e8;
  longlong *plStack_e0;
  undefined8 uStack_d8;
  longlong *plStack_d0;
  undefined4 uStack_c8;
  undefined8 *puStack_c0;
  longlong alStack_b8 [3];
  undefined8 uStack_a0;
  longlong *plStack_98;
  undefined4 uStack_90;
  undefined1 auStack_88 [8];
  undefined1 auStack_80 [16];
  longlong alStack_70 [3];
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  undefined1 auStack_40 [8];
  longlong *plStack_38;
  
  uVar16 = (undefined2)((uint)in_stack_fffffffffffffee8 >> 0x10);
  cVar5 = FUN_1414d5a10();
  if (cVar5 == '\0') goto LAB_1414ec042;
  lVar6 = FUN_1414e0350(param_1);
  plVar7 = (longlong *)FUN_141a544d0(alStack_b8,0);
  iVar12 = *(int *)(lVar6 + 0x90);
  if (iVar12 == (int)plVar7[1]) {
    if (iVar12 < 2) {
      bVar14 = true;
    }
    else {
      psVar8 = *(short **)(lVar6 + 0x88);
      lVar6 = *plVar7 - (longlong)psVar8;
      do {
        sVar3 = *psVar8;
        sVar4 = *(short *)((longlong)psVar8 + lVar6);
        if (sVar3 != sVar4) break;
        psVar8 = psVar8 + 1;
      } while (sVar4 != 0);
      bVar14 = sVar3 == sVar4;
    }
  }
  else {
    bVar14 = (int)plVar7[1] + iVar12 == 1;
  }
  if (alStack_b8[0] != 0) {
    FUN_141ca4720();
  }
  if (!bVar14) {
    plStack_e0 = alStack_b8;
    uVar9 = FUN_141ca3870(alStack_b8,&UNK_144b7e110,&UNK_144b7dcf8,&UNK_144b7e0c0);
    auStack_108[0] = 0;
    FUN_14157d880(param_1,uVar9,0,0);
    goto LAB_1414ec042;
  }
  plVar7 = (longlong *)FUN_141d52820(auStack_88);
  if (*plVar7 < *(longlong *)(param_1 + 0xe8)) {
    plVar7 = (longlong *)FUN_141d52820(&uStack_f0);
    lVar6 = *plVar7;
    lVar11 = *(longlong *)(param_1 + 0xe8);
LAB_1414ebc83:
    fVar15 = (float)((double)(lVar11 - lVar6) * 1e-07);
    iVar12 = -((int)ROUND(-0.5 - (fVar15 + fVar15)) >> 1);
  }
  else {
    plVar7 = (longlong *)FUN_141d52820(&uStack_f0);
    if (*plVar7 < *(longlong *)(param_1 + 0xf0)) {
      plVar7 = (longlong *)FUN_141d52820(&puStack_c0);
      lVar6 = *plVar7;
      lVar11 = *(longlong *)(param_1 + 0xf0);
      goto LAB_1414ebc83;
    }
    iVar12 = 0;
  }
  if (0 < iVar12) {
    plStack_e0 = alStack_70;
    uVar9 = FUN_141ca3870(auStack_58,&UNK_144b7e1b0,&UNK_144b7dcf8,&UNK_144b7e170);
    uVar9 = FUN_141cc5630(auStack_80,uVar9);
    uVar9 = FUN_1414cbbc0(alStack_70,uVar9,iVar12);
    auStack_108[0] = 0;
    FUN_14157d880(param_1,uVar9,0,0);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar7 = plStack_50 + 1;
      lVar6 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plStack_50 + 0xc);
        iVar12 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar12 == 1) {
          (**(code **)(*plStack_50 + 8))(plStack_50,1);
        }
      }
    }
LAB_1414ec042:
    if (*param_4 != 0) {
      FUN_141ca4720();
    }
    return 0;
  }
  if (*(char *)(*(longlong *)(param_1 + 0x140) + 0x2a) != '\0') {
    puStack_c0 = &uStack_f0;
    uStack_f0 = 0;
    uStack_e8 = 0;
    FUN_140813ba0(&uStack_f0,0x14);
    iVar12 = (int)uStack_e8 + 0x14;
    uStack_e8 = CONCAT44(uStack_e8._4_4_,iVar12);
    if (uStack_e8._4_4_ < iVar12) {
      FUN_1408136b0(&uStack_f0);
    }
    FUN_1408b88b0(uStack_f0,0x14,&UNK_144b7e210,0x14,CONCAT22(uVar16,0x3f));
    uVar9 = FUN_141a5c230(alStack_b8,&uStack_f0);
    auStack_108[0] = 0;
    FUN_14157d880(param_1,uVar9,0,0);
    goto LAB_1414ec042;
  }
  FUN_141c89bc0(&uStack_d8);
  lVar6 = FUN_1414e1480(param_1);
  if ((*(longlong *)(lVar6 + 0x28) != -1) && (cVar5 = FUN_1414ee360(lVar6), cVar5 != '\0')) {
    lVar11 = *(longlong *)(lVar6 + 0x48);
    lVar6 = (longlong)*(int *)(lVar6 + 0x50) * 0x80 + lVar11;
    for (; lVar11 != lVar6; lVar11 = lVar11 + 0x80) {
      if (*(char *)(lVar11 + 0x4e) != '\0') {
        puVar10 = (undefined8 *)
                  FUN_141ca3870(auStack_40,&UNK_144b7f240,&UNK_144b7f220,&UNK_144b7f1d0);
        uVar9 = *puVar10;
        *puVar10 = uStack_d8;
        plVar7 = (longlong *)puVar10[1];
        puVar10[1] = plStack_d0;
        uStack_c8 = *(undefined4 *)(puVar10 + 2);
        uStack_d8 = uVar9;
        plStack_d0 = plVar7;
        if (plStack_38 != (longlong *)0x0) {
          LOCK();
          plVar7 = plStack_38 + 1;
          lVar6 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_38)(plStack_38);
            LOCK();
            piVar1 = (int *)((longlong)plStack_38 + 0xc);
            iVar12 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar12 == 1) {
              (**(code **)(*plStack_38 + 8))(plStack_38,1);
            }
          }
        }
        puStack_f8 = &uStack_a0;
        uStack_a0 = uStack_d8;
        plStack_98 = plStack_d0;
        if (plStack_d0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
          UNLOCK();
        }
        uStack_90 = uStack_c8;
        plStack_e0 = (longlong *)0x0;
        FUN_14157d880(param_1,&uStack_a0,0,0);
        plVar7 = plStack_d0;
        if (plStack_d0 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_d0 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_d0)(plStack_d0);
            LOCK();
            piVar1 = (int *)((longlong)plVar7 + 0xc);
            iVar12 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar12 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7,1);
            }
          }
        }
        goto LAB_1414ec042;
      }
    }
  }
  plVar7 = plStack_d0;
  lVar6 = *(longlong *)(param_1 + 0x140);
  if (*(char *)(lVar6 + 0x28) != '\0') {
    if (plStack_d0 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_d0 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_d0)(plStack_d0);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar12 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar12 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7,1);
        }
      }
    }
    goto LAB_1414ec042;
  }
  if (*(char *)(lVar6 + 0x29) != '\0') {
    if (plStack_d0 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_d0 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_d0)(plStack_d0);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar12 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar12 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7,1);
        }
      }
    }
    goto LAB_1414ec042;
  }
  if (*(char *)(lVar6 + 0x2a) != '\0') {
    if (plStack_d0 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_d0 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_d0)(plStack_d0);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar12 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar12 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7,1);
        }
      }
    }
    goto LAB_1414ec042;
  }
  if (param_5 == '\x01') {
    uVar13 = 1;
    uVar9 = FUN_140805450(auStack_108,param_4);
  }
  else if (param_5 == '\a') {
    uVar13 = 7;
    uVar9 = FUN_140805450(auStack_108,param_4);
  }
  else {
    if (param_5 == '\x03') {
      uVar13 = 3;
    }
    else if (param_5 == '\t') {
      uVar13 = 9;
    }
    else {
      if (param_5 != '\n') {
        if (param_5 != '\x04') {
          uVar9 = FUN_140805450(auStack_108,param_4);
          FUN_1414fb5c0(param_1,param_2,param_3,uVar9,param_5);
        }
        goto LAB_1414ec10d;
      }
      uVar13 = 10;
    }
    uVar9 = FUN_140805450(auStack_108,param_4);
    param_2 = 0;
  }
  FUN_1414fb5c0(param_1,param_2,param_3,uVar9,uVar13);
  lVar6 = FUN_1414e04a0(param_1);
  *(undefined4 *)(lVar6 + 0x2cc) = uVar13;
LAB_1414ec10d:
  if (plStack_d0 != (longlong *)0x0) {
    LOCK();
    plVar7 = plStack_d0 + 1;
    lVar6 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_d0)(plStack_d0);
      LOCK();
      piVar1 = (int *)((longlong)plStack_d0 + 0xc);
      iVar12 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar12 == 1) {
        (**(code **)(*plStack_d0 + 8))(plStack_d0,1);
      }
    }
  }
  if (*param_4 != 0) {
    FUN_141ca4720();
  }
  return 1;
}


