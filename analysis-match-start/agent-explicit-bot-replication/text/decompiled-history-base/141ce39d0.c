
longlong FUN_141ce39d0(longlong param_1,longlong param_2,short *param_3,undefined8 param_4,
                      undefined8 *param_5)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  short sVar4;
  bool bVar5;
  bool bVar6;
  int iVar7;
  longlong lVar8;
  short *psVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  longlong lVar12;
  short *psVar13;
  undefined **ppuVar14;
  int iVar15;
  undefined *puVar16;
  int iVar17;
  undefined *puStack_118;
  undefined8 uStack_110;
  short *psStack_108;
  undefined8 uStack_100;
  undefined *puStack_f8;
  undefined8 uStack_f0;
  longlong lStack_e8;
  undefined8 uStack_e0;
  undefined *puStack_d8;
  int aiStack_d0 [2];
  undefined8 uStack_c8;
  longlong *plStack_c0;
  undefined8 uStack_b8;
  longlong *plStack_b0;
  undefined *puStack_a8;
  int iStack_a0;
  undefined4 uStack_9c;
  undefined *puStack_98;
  int iStack_90;
  undefined4 uStack_8c;
  undefined *puStack_88;
  short *psStack_80;
  undefined4 uStack_78;
  longlong lStack_70;
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined1 auStack_60 [8];
  longlong *plStack_58;
  undefined1 auStack_50 [8];
  longlong *plStack_48;
  undefined1 auStack_40 [24];
  
  lVar8 = 0;
  uStack_78 = 0;
  iVar7 = wcsncmp(param_2,&UNK_144ef3a30,9);
  if (iVar7 != 0) {
    iVar7 = wcsncmp(param_2,&UNK_144ef3a48,7);
    if (iVar7 == 0) {
      psVar9 = (short *)(param_2 + 0xe);
      sVar4 = *(short *)(param_2 + 0xe);
      while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
        psVar13 = psVar9 + 1;
        psVar9 = psVar9 + 1;
        sVar4 = *psVar13;
      }
      if (*psVar9 == 0x28) {
        psVar13 = psVar9 + 1;
        if (psVar9 == (short *)0x0) {
          psVar13 = (short *)0x0;
        }
        if (psVar13 != (short *)0x0) {
          sVar4 = *psVar13;
          lStack_e8 = 0;
          uStack_e0 = 0;
          while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
            psVar9 = psVar13 + 1;
            psVar13 = psVar13 + 1;
            sVar4 = *psVar9;
          }
          lVar12 = FUN_141ce6240(psVar13,&lStack_e8);
          if ((lVar12 != 0) &&
             (psVar9 = (short *)func_0x000141cec680(lVar12,0x2c), psVar9 != (short *)0x0)) {
            sVar4 = *psVar9;
            while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
              psVar13 = psVar9 + 1;
              psVar9 = psVar9 + 1;
              sVar4 = *psVar13;
            }
            lVar12 = FUN_141ce6240(psVar9,param_1 + 0x10);
            if (lVar12 != 0) {
              lVar8 = func_0x000141cec680();
              if (lVar8 == 0) {
                lVar8 = 0;
              }
              else {
                if ((int)uStack_e0 < 2) {
                  uVar10 = FUN_141d52750(auStack_40);
                  FUN_141d5a0a0(uVar10,&lStack_70,0);
                  if (lStack_e8 != 0) {
                    FUN_141ca4720();
                  }
                  lStack_e8 = lStack_70;
                  uStack_e0 = CONCAT44(uStack_64,uStack_68);
                }
                if (param_3 == (short *)0x0) {
                  psStack_80 = param_3;
                  ppuVar14 = &puStack_88;
                  bVar6 = false;
                  bVar5 = true;
                  puVar16 = (undefined *)0x0;
                }
                else {
                  puVar16 = (undefined *)0x0;
                  iVar7 = 0;
                  puStack_118 = (undefined *)0x0;
                  uStack_110 = 0;
                  if (*param_3 != 0) {
                    lVar12 = -1;
                    do {
                      lVar12 = lVar12 + 1;
                    } while (param_3[lVar12] != 0);
                    iVar15 = (int)lVar12 + 1;
                    iVar17 = 0;
                    if (0 < iVar15) {
                      FUN_140813ba0(&puStack_118,iVar15);
                      iVar7 = (int)uStack_110;
                      iVar17 = uStack_110._4_4_;
                    }
                    uStack_110 = CONCAT44(uStack_110._4_4_,iVar7 + iVar15);
                    if (iVar17 < iVar7 + iVar15) {
                      FUN_1408136b0(&puStack_118);
                    }
                    puVar16 = puStack_118;
                    FUN_141c6cfd0(puStack_118,param_3,(longlong)iVar15 * 2);
                  }
                  ppuVar14 = &puStack_118;
                  bVar6 = true;
                  bVar5 = false;
                }
                *ppuVar14 = (undefined *)0x0;
                iStack_90 = *(int *)(ppuVar14 + 1);
                uStack_8c = *(undefined4 *)((longlong)ppuVar14 + 0xc);
                ppuVar14[1] = (undefined *)0x0;
                puStack_98 = puVar16;
                if ((bVar5) && (puStack_88 != (undefined *)0x0)) {
                  FUN_141ca4720();
                }
                if ((bVar6) && (puStack_118 != (undefined *)0x0)) {
                  FUN_141ca4720();
                }
                FUN_141cecbe0(&puStack_98);
                if ((int)uStack_e0 < 2) {
                  puStack_d8 = &UNK_1444f7a80;
                  aiStack_d0[0] = 0;
                }
                else {
                  uVar10 = FUN_141cdad50();
                  FUN_141cd4b80(uVar10,&lStack_e8,&puStack_d8,aiStack_d0);
                }
                if (iStack_90 < 2) {
                  puStack_a8 = &UNK_1444f7a80;
                  iStack_a0 = 0;
                }
                else {
                  uVar10 = FUN_141cdad50();
                  FUN_141cd4b80(uVar10,&puStack_98,&puStack_a8,&iStack_a0);
                }
                uVar10 = FUN_141cd6b70();
                puVar11 = (undefined8 *)
                          FUN_141cd7610(uVar10,auStack_50,&puStack_a8,&puStack_d8,param_1 + 0x10);
                plStack_b0 = (longlong *)puVar11[1];
                uStack_b8 = *puVar11;
                if (plStack_b0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_b0 + 1) = (int)plStack_b0[1] + 1;
                  UNLOCK();
                }
                if (param_5 != &uStack_b8) {
                  *param_5 = uStack_b8;
                  uStack_b8 = 0;
                  FUN_140825a80(param_5 + 1,&plStack_b0);
                }
                plVar3 = plStack_b0;
                if (plStack_b0 != (longlong *)0x0) {
                  LOCK();
                  plVar1 = plStack_b0 + 1;
                  lVar12 = *plVar1;
                  *(int *)plVar1 = (int)*plVar1 + -1;
                  UNLOCK();
                  if ((int)lVar12 == 1) {
                    (**(code **)*plStack_b0)(plStack_b0);
                    LOCK();
                    piVar2 = (int *)((longlong)plVar3 + 0xc);
                    iVar7 = *piVar2;
                    *piVar2 = *piVar2 + -1;
                    UNLOCK();
                    if (iVar7 == 1) {
                      (**(code **)(*plStack_b0 + 8))(plStack_b0,1);
                    }
                  }
                }
                if (plStack_48 != (longlong *)0x0) {
                  LOCK();
                  plVar3 = plStack_48 + 1;
                  lVar12 = *plVar3;
                  *(int *)plVar3 = (int)*plVar3 + -1;
                  UNLOCK();
                  if ((int)lVar12 == 1) {
                    (**(code **)*plStack_48)(plStack_48);
                    LOCK();
                    piVar2 = (int *)((longlong)plStack_48 + 0xc);
                    iVar7 = *piVar2;
                    *piVar2 = *piVar2 + -1;
                    UNLOCK();
                    if (iVar7 == 1) {
                      (**(code **)(*plStack_48 + 8))(plStack_48,1);
                    }
                  }
                }
                *(undefined2 *)(param_1 + 8) = 0;
                if (puStack_98 != (undefined *)0x0) {
                  FUN_141ca4720();
                }
              }
            }
          }
          if (lStack_e8 != 0) {
            FUN_141ca4720();
          }
          return lVar8;
        }
      }
    }
    return 0;
  }
  psVar9 = (short *)(param_2 + 0x12);
  sVar4 = *(short *)(param_2 + 0x12);
  while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
    psVar13 = psVar9 + 1;
    psVar9 = psVar9 + 1;
    sVar4 = *psVar13;
  }
  if (*psVar9 != 0x28) {
    return 0;
  }
  psVar13 = psVar9 + 1;
  if (psVar9 == (short *)0x0) {
    psVar13 = (short *)0x0;
  }
  if (psVar13 == (short *)0x0) {
    return 0;
  }
  sVar4 = *psVar13;
  psStack_108 = (short *)0x0;
  uStack_100 = 0;
  while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
    psVar9 = psVar13 + 1;
    psVar13 = psVar13 + 1;
    sVar4 = *psVar9;
  }
  lVar8 = FUN_141ce6240(psVar13,&psStack_108);
  if ((lVar8 == 0) || (psVar9 = (short *)func_0x000141cec680(lVar8,0x2c), psVar9 == (short *)0x0)) {
    lVar8 = 0;
    goto code_r0x000141ce3daf;
  }
  puStack_f8 = (undefined *)0x0;
  uStack_f0 = 0;
  sVar4 = *psVar9;
  while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
    psVar13 = psVar9 + 1;
    psVar9 = psVar9 + 1;
    sVar4 = *psVar13;
  }
  lVar8 = FUN_141ce6240(psVar9,&puStack_f8);
  if ((lVar8 == 0) || (psVar9 = (short *)func_0x000141cec680(lVar8,0x2c), psVar9 == (short *)0x0)) {
code_r0x000141ce3d98:
    lVar8 = 0;
  }
  else {
    sVar4 = *psVar9;
    while ((sVar4 != 0 && ((sVar4 == 0x20 || (sVar4 == 9))))) {
      psVar13 = psVar9 + 1;
      psVar9 = psVar9 + 1;
      sVar4 = *psVar13;
    }
    lVar8 = FUN_141ce6240(psVar9,param_1 + 0x10);
    if ((lVar8 == 0) || (lVar8 = func_0x000141cec680(lVar8,0x29), lVar8 == 0))
    goto code_r0x000141ce3d98;
    iVar7 = (int)uStack_f0;
    if ((int)uStack_f0 < 2) {
      uVar10 = FUN_141d52750(&puStack_88);
      FUN_141d5a0a0(uVar10,&puStack_a8,0);
      if (puStack_f8 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      puStack_f8 = puStack_a8;
      uStack_f0 = CONCAT44(uStack_9c,iStack_a0);
      iVar7 = iStack_a0;
    }
    iVar17 = (int)uStack_100;
    if ((((int)uStack_100 != 0) && (0 < (int)uStack_100 + -1)) &&
       (psStack_108[(longlong)((int)uStack_100 + -1) + -1] == 0x5d)) {
      psVar9 = psStack_108 + (int)uStack_100;
      do {
        if (psVar9 == psStack_108) goto code_r0x000141ce3c5c;
        psVar9 = psVar9 + -1;
      } while (*psVar9 != 0x5b);
      iVar15 = (int)((longlong)psVar9 - (longlong)psStack_108 >> 1);
      if (iVar15 != -1) {
        iVar17 = ((int)uStack_100 + -1) - iVar15;
        iVar7 = ((int)uStack_100 + -1) - iVar15;
        if (-1 < iVar17) {
          if (iVar17 < iVar7) {
            iVar7 = iVar17;
          }
          if (iVar7 != 0) {
            iVar17 = ((int)uStack_100 - iVar7) - iVar15;
            if (iVar17 != 0) {
              func_0x0001443f745a(psStack_108 + iVar15,psStack_108 + (iVar7 + iVar15),
                                  (longlong)iVar17 * 2);
            }
            uStack_100 = CONCAT44(uStack_100._4_4_,(int)uStack_100 - iVar7);
          }
        }
        FUN_141c56730(&psStack_108);
        iVar7 = (int)uStack_f0;
        iVar17 = (int)uStack_100;
      }
    }
code_r0x000141ce3c5c:
    if (iVar7 < 2) {
      puStack_118 = &UNK_1444f7a80;
      uStack_110 = uStack_110 & 0xffffffff00000000;
    }
    else {
      uVar10 = FUN_141cdad50();
      FUN_141cd4b80(uVar10,&puStack_f8,&puStack_118,&uStack_110);
      iVar17 = (int)uStack_100;
    }
    if (iVar17 < 2) {
      puStack_d8 = &UNK_1444f7a80;
      aiStack_d0[0] = 0;
    }
    else {
      uVar10 = FUN_141cdad50();
      FUN_141cd4b80(uVar10,&psStack_108,&puStack_d8,aiStack_d0);
    }
    uVar10 = FUN_141cd6b70();
    puVar11 = (undefined8 *)FUN_141cd7610(uVar10,auStack_60,&puStack_d8,&puStack_118,param_1 + 0x10)
    ;
    plStack_c0 = (longlong *)puVar11[1];
    uStack_c8 = *puVar11;
    if (plStack_c0 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_c0 + 1) = (int)plStack_c0[1] + 1;
      UNLOCK();
    }
    if (param_5 != &uStack_c8) {
      *param_5 = uStack_c8;
      uStack_c8 = 0;
      FUN_140825a80(param_5 + 1,&plStack_c0);
    }
    plVar3 = plStack_c0;
    if (plStack_c0 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_c0 + 1;
      lVar12 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
        (**(code **)*plStack_c0)(plStack_c0);
        LOCK();
        piVar2 = (int *)((longlong)plVar3 + 0xc);
        iVar7 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plStack_c0 + 8))(plStack_c0,1);
        }
      }
    }
    if (plStack_58 != (longlong *)0x0) {
      LOCK();
      plVar3 = plStack_58 + 1;
      lVar12 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
        (**(code **)*plStack_58)(plStack_58);
        LOCK();
        piVar2 = (int *)((longlong)plStack_58 + 0xc);
        iVar7 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plStack_58 + 8))(plStack_58,1);
        }
      }
    }
    *(undefined2 *)(param_1 + 8) = 0;
  }
  if (puStack_f8 != (undefined *)0x0) {
    FUN_141ca4720();
  }
code_r0x000141ce3daf:
  if (psStack_108 != (short *)0x0) {
    FUN_141ca4720();
  }
  return lVar8;
}

