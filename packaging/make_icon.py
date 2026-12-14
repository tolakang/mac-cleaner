"""Generates packaging/icon.png (1024x1024). Needs: pip install cairocffi"""
import cairocffi as cairo, math
S=1024
surf=cairo.ImageSurface(cairo.FORMAT_ARGB32,S,S); c=cairo.Context(surf)
def squircle(c,cx,cy,r,n=5.0,steps=720):
    for i in range(steps+1):
        t=2*math.pi*i/steps; ct,st=math.cos(t),math.sin(t)
        x=cx+r*math.copysign(abs(ct)**(2/n),ct); y=cy+r*math.copysign(abs(st)**(2/n),st)
        (c.move_to if i==0 else c.line_to)(x,y)
    c.close_path()
c.save(); c.translate(0,16); squircle(c,512,512,452); c.set_source_rgba(0.0,0.06,0.2,0.28); c.fill(); c.restore()
squircle(c,512,512,452)
g=cairo.LinearGradient(120,80,900,980); g.add_color_stop_rgb(0,0.12,0.80,0.84); g.add_color_stop_rgb(1,0.16,0.33,0.88)
c.set_source(g); c.fill()
squircle(c,512,512,452); c.clip()
h=cairo.LinearGradient(0,60,0,520); h.add_color_stop_rgba(0,1,1,1,0.16); h.add_color_stop_rgba(1,1,1,0,0)
c.set_source(h); c.paint(); c.reset_clip()
def rrect(c,x,y,w,h,r):
    c.new_sub_path(); c.arc(x+w-r,y+r,r,-math.pi/2,0); c.arc(x+w-r,y+h-r,r,0,math.pi/2)
    c.arc(x+r,y+h-r,r,math.pi/2,math.pi); c.arc(x+r,y+r,r,math.pi,1.5*math.pi); c.close_path()
# broom drawn on its own layer so the grooves cut only the broom
c.push_group()
c.translate(500,520); c.rotate(math.radians(38))
c.set_source_rgb(1,1,1)
rrect(c,-26,-400,52,360,26); c.fill()
rrect(c,-62,-60,124,60,18); c.fill()
c.move_to(-110,10); c.line_to(110,10); c.line_to(170,235)
c.curve_to(170,260,150,272,125,272); c.line_to(-125,272); c.curve_to(-150,272,-170,260,-170,235); c.close_path(); c.fill()
c.set_operator(cairo.OPERATOR_CLEAR); c.set_line_width(13); c.set_line_cap(cairo.LINE_CAP_ROUND)
for x0,x1 in ((-64,-84),(0,0),(64,84)):
    c.move_to(x0,95); c.line_to(x1,232); c.stroke()
broom=c.pop_group()
c.set_source(broom); c.paint()
def star(cx,cy,r,k=0.22):
    pts=[(cx,cy-r),(cx+r,cy),(cx,cy+r),(cx-r,cy)]
    c.move_to(*pts[0])
    for i in range(4):
        nx=pts[(i+1)%4]
        q=(cx+(pts[i][0]-cx)*k+(nx[0]-cx)*k, cy+(pts[i][1]-cy)*k+(nx[1]-cy)*k)
        c.curve_to(*q,*q,*nx)
    c.close_path(); c.set_source_rgb(1,1,1); c.fill()
star(760,720,96); star(640,810,48); star(840,590,42)
surf.write_to_png("packaging/icon.png")
