
undefined8 FUN_141ceff60(longlong param_1,undefined8 param_2,longlong *param_3,char param_4)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  bool bVar4;
  char cVar5;
  undefined8 uVar6;
  int iVar7;
  int iVar8;
  longlong *plVar9;
  longlong lVar10;
  int iVar11;
  int iVar12;
  short *psVar13;
  int iVar14;
  int iVar15;
  bool bVar16;
  undefined4 uVar17;
  short *psStack_b0;
  ulonglong uStack_a8;
  longlong lStack_a0;
  undefined8 uStack_98;
  longlong lStack_90;
  int iStack_88;
  undefined4 uStack_84;
  longlong lStack_80;
  int iStack_78;
  undefined4 uStack_74;
  longlong lStack_70;
  int iStack_68;
  undefined4 uStack_64;
  longlong lStack_60;
  longlong *plStack_58;
  
  lVar3 = *param_3;
  iVar11 = 0;
  uVar17 = 0;
  bVar16 = false;
  psStack_b0 = (short *)0x0;
  uStack_a8 = 0;
  uStack_a8._0_4_ = 0;
  lStack_a0 = 0;
  uStack_98 = 0;
  uStack_98._0_4_ = 0;
  if (lVar3 == 0) {
    plVar9 = plStack_58;
  }
  else {
    plVar9 = (longlong *)param_3[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
      UNLOCK();
    }
    bVar16 = true;
    lStack_60 = lVar3;
    plStack_58 = plVar9;
    uVar6 = FUN_141cd6b70();
    cVar5 = FUN_141cd47a0(uVar6,&lStack_60,&psStack_b0,&lStack_a0);
    if (cVar5 != '\0') {
      bVar4 = true;
      iVar14 = (int)uStack_a8;
      iVar15 = (int)uStack_98;
      goto code_r0x000141cf0011;
    }
  }
  bVar4 = false;
  iVar14 = (int)uStack_a8;
  iVar15 = (int)uStack_98;
code_r0x000141cf0011:
  plVar2 = plStack_58;
  if ((bVar16) && (plVar9 != (longlong *)0x0)) {
    LOCK();
    plVar9 = plVar9 + 1;
    lVar3 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*plStack_58)(plStack_58);
      LOCK();
      piVar1 = (int *)((longlong)plVar2 + 0xc);
      iVar14 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar14 == 1) {
        (**(code **)(*plStack_58 + 8))(plStack_58,1);
      }
    }
    iVar14 = (int)uStack_a8;
    iVar15 = (int)uStack_98;
  }
  lVar3 = lStack_a0;
  if (bVar4) {
    if ((((param_4 != '\0') && (iVar14 != 0)) && (0 < iVar14 + -1)) &&
       (psStack_b0[(longlong)(iVar14 + -1) + -1] == 0x5d)) {
      psVar13 = psStack_b0 + iVar14;
      do {
        if (psVar13 == psStack_b0) goto code_r0x000141cf011c;
        psVar13 = psVar13 + -1;
      } while (*psVar13 != 0x5b);
      lVar10 = (longlong)psVar13 - (longlong)psStack_b0 >> 1;
      iVar12 = (int)lVar10;
      if (iVar12 != -1) {
        iVar7 = (iVar14 + -1) - iVar12;
        iVar8 = (iVar14 + -1) - iVar12;
        if (-1 < iVar7) {
          if (iVar7 < iVar8) {
            iVar8 = iVar7;
          }
          if (iVar8 != 0) {
            iVar7 = (iVar14 - iVar8) - iVar12;
            if (iVar7 != 0) {
              func_0x0001443f745a(psStack_b0 + iVar12,psStack_b0 + (iVar8 + iVar12),
                                  (longlong)iVar7 * 2,lVar10,uVar17);
              iVar14 = (int)uStack_a8;
            }
            uStack_a8 = CONCAT44(uStack_a8._4_4_,iVar14 - iVar8);
          }
        }
        FUN_141c56730(&psStack_b0);
      }
    }
code_r0x000141cf011c:
    FUN_141c42e00(param_2,&UNK_144ef42d8,0xb);
    psVar13 = psStack_b0;
    lVar10 = (longlong)(int)uStack_a8;
    lStack_90 = 0;
    iStack_88 = (int)uStack_a8;
    if ((int)uStack_a8 == 0) {
      uStack_84 = 0;
    }
    else {
      FUN_1408132f0(&lStack_90,uStack_a8 & 0xffffffff,0);
      func_0x0001443f7454(lStack_90,psVar13,lVar10 * 2);
    }
    FUN_141c538f0(&lStack_90,0);
    iVar14 = iStack_88 + -1;
    if (iStack_88 == 0) {
      iVar14 = 0;
    }
    FUN_141c42e00(param_2,lStack_90,iVar14);
    if (lStack_90 != 0) {
      FUN_141ca4720();
    }
    FUN_141c42e00(param_2,&UNK_144ef42f0,4);
    lStack_80 = 0;
    iStack_78 = iVar15;
    if (iVar15 == 0) {
      uStack_74 = 0;
    }
    else {
      FUN_1408132f0(&lStack_80,iVar15,0);
      func_0x0001443f7454(lStack_80,lVar3,(longlong)iVar15 * 2);
    }
    FUN_141c538f0(&lStack_80,0);
    iVar14 = iStack_78 + -1;
    if (iStack_78 == 0) {
      iVar14 = 0;
    }
    FUN_141c42e00(param_2,lStack_80,iVar14);
    if (lStack_80 != 0) {
      FUN_141ca4720();
    }
    FUN_141c42e00(param_2,&UNK_144ef42f0,4);
    lStack_70 = 0;
    iStack_68 = *(int *)(param_1 + 0x18);
    lVar10 = (longlong)iStack_68;
    uVar6 = *(undefined8 *)(param_1 + 0x10);
    if (iStack_68 == 0) {
      uStack_64 = 0;
    }
    else {
      FUN_1408132f0(&lStack_70,iStack_68,0);
      func_0x0001443f7454(lStack_70,uVar6,lVar10 * 2);
    }
    FUN_141c538f0(&lStack_70,0);
    if (iStack_68 != 0) {
      iVar11 = iStack_68 + -1;
    }
    FUN_141c42e00(param_2,lStack_70,iVar11);
    if (lStack_70 != 0) {
      FUN_141ca4720();
    }
    FUN_141c42e00(param_2,&UNK_144ef31d4,2);
    if (lVar3 != 0) {
      FUN_141ca4720(lVar3);
    }
    if (psStack_b0 != (short *)0x0) {
      FUN_141ca4720();
    }
    plVar9 = (longlong *)param_3[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar9 + 1;
      lVar3 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9,1);
        }
      }
    }
    uVar6 = 1;
  }
  else {
    if (lStack_a0 != 0) {
      FUN_141ca4720(lStack_a0);
    }
    if (psStack_b0 != (short *)0x0) {
      FUN_141ca4720(psStack_b0);
    }
    plVar9 = (longlong *)param_3[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar9 + 1;
      lVar3 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9,1);
        }
      }
    }
    uVar6 = 0;
  }
  return uVar6;
}

