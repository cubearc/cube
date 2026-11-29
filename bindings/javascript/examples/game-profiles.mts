import { createCube } from '@cubearc/cube';

const cube = await createCube();
const { report } = cube.execute({
  operation: 'game.chess.apply', version: 1,
  inputs: {
    fen: 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1',
    moves: ['e2e4'],
  },
});
if (report.position.position.active_color !== 'black' || !report.moves.includes('e7e5')) {
  throw new Error('Unexpected reply options after e2e4');
}
