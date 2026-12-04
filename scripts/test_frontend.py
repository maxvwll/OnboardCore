from playwright.sync_api import sync_playwright
from pathlib import Path
import os
with sync_playwright() as p:
 b=p.chromium.launch(executable_path=os.getenv("OC_CHROMIUM"),args=['--no-sandbox'])
 page=b.new_page(viewport={'width':960,'height':670});err=[];page.on('pageerror',lambda e:err.append(str(e)))
 page.goto((Path(__file__).resolve().parents[1]/'apps/desktop/frontend/index.html').as_uri())
 assert page.get_by_role('heading',name='Mouse USB').count()==1
 page.get_by_role('button',name='Com bateria').click()
 assert page.get_by_role('heading',name='Mouse USB').count()==0
 page.get_by_role('button',name='Todos',exact=True).click()
 page.get_by_role('button',name='Ponteiro e botões').first.click()
 page.locator('#controls select').first.select_option('1')
 page.get_by_role('button',name='Aplicar ajustes').click()
 assert 'atualizada' in page.locator('#profile-note').inner_text()
 page.get_by_role('button',name='Fechar editor').click()
 page.get_by_role('button',name='Modo Xbox 360').click();page.get_by_role('button',name='Ativar modo Xbox').click()
 assert page.get_by_role('button',name='Desativar modo Xbox').count()==1
 page.get_by_role('button',name='Fechar editor').click()
 page.get_by_role('button',name='Área da mesa').click()
 assert page.locator('dialog input').count()==5
 page.get_by_role('button',name='Aplicar área').click()
 page.get_by_role('button',name='Fechar editor').click()
 page.get_by_role('button',name='Configurar mouse').click()
 assert page.locator('dialog select').count()>2
 page.get_by_role('button',name='Fechar editor').click()
 page.get_by_role('button',name='Áudio',exact=True).click();page.locator('dialog input[type=checkbox]').check()
 page.get_by_role('button',name='Aplicar áudio').click();assert 'atualizada' in page.locator('#profile-note').inner_text()
 page.get_by_role('button',name='Fechar editor').click()
 page.locator('summary').click();page.get_by_role('button',name='Vincular conexões').click()
 page.locator('#controls select').nth(0).select_option('example-0');page.locator('#controls select').nth(1).select_option('example-1')
 page.get_by_role('button',name='Vincular ao mesmo periférico').click();page.get_by_role('button',name='Fechar editor').click()
 assert page.get_by_role('heading',name='Mouse sem fio',exact=True).count()==0
 page.get_by_role('button',name='Vincular conexões').click();page.get_by_role('button',name='Desvincular').click();page.get_by_role('button',name='Fechar editor').click()
 assert page.get_by_role('heading',name='Mouse sem fio',exact=True).count()==1
 page.locator('summary').click();page.evaluate("scrollTo(0,0)")
 for w in (960,382,340):
  page.set_viewport_size({'width':w,'height':670})
  assert page.evaluate('document.body.scrollWidth <= innerWidth')
 page.get_by_role('button',name='Mini-painel').click()
 assert page.get_by_role('heading',name='Baterias').count()==1
 page.get_by_role('button',name='Abrir painel').click()
 assert not err,err
 print('OK: filtro, mouse genérico, Xbox, mesa, perfil HID++, mini, 3 larguras e 0 erros JavaScript')
 b.close()
